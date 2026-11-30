"""A Gymnasium environment over `Sts2Sim`: tensor observations, one masked `Discrete` action."""

from __future__ import annotations

from typing import Any, Optional

import gymnasium as gym
import numpy as np
from gymnasium import spaces

from sts2rl import rewards, scenarios
from sts2rl.config import ascension_range, character_names, flag, known_keys, positive_int, reward_function, scenario_spec
from sts2rl.guard import ReopenGuard
from sts2rl.sim import CHARACTERS, Sts2Sim, layout

_LAYOUT = layout()
CONFIG_KEYS = frozenset({"mode", "characters", "ascension", "scenario", "reward_fn", "max_steps", "auto_single_action", "guard_reopen"})


def observation_space() -> spaces.Dict:
    """`action_mask`, `counts` and, per group `g` of `layout()["groups"]`, `{g}_ids` and
    `{g}_feats`."""
    groups = _LAYOUT["groups"]
    d: dict[str, spaces.Space] = {
        "action_mask": spaces.Box(0, 1, (_LAYOUT["actions"]["n"],), np.int8),
        "counts": spaces.Box(0, max(g["rows"] for g in groups), (len(groups),), np.int32),
    }
    for g in groups:
        rows = g["rows"]
        high = np.tile(np.array([c["vocab"] - 1 for c in g["ids"]], np.int32), (rows, 1))
        d[f"{g['name']}_ids"] = spaces.Box(np.zeros_like(high), high, dtype=np.int32)
        d[f"{g['name']}_feats"] = spaces.Box(-np.inf, np.inf, (rows, len(g["feats"])), np.float32)
    return spaces.Dict(d)


class Sts2Env(gym.Env):
    """Slay the Spire 2 as a single-agent environment.

    Config (a dict, as RLlib's `env_config`; all optional; another key raises `ValueError`):

    - `mode`: `"run"` (default; an episode is a whole run) or `"combat"` (one fight).
    - `characters`: names to sample from each episode (default: all five).
    - `ascension`: an int, or `(low, high)` to sample from inclusively (default 0).
    - `scenario`: combat mode only; a dict, or a function of a `numpy` generator returning one
      (default: `scenarios.starter_vs_act_encounters()`).
    - `reward_fn`: see `sts2rl.rewards` (default: `rewards.sparse`).
    - `max_steps`: agent decisions per episode before it is truncated (default 10,000).
    - `auto_single_action`: when only one action is legal, take it without asking (default true).
    - `guard_reopen`: mask an option of a room screen that opened a selection the agent then
      backed out of with nothing changed, until the screen is left (see `sts2rl.guard`; default
      false).

    Set `env.recorder` to a `sts2rl.record.RunRecorder` to record every episode as a run log for
    the dashboard: each reset starts a run (before the steps taken on the agent's behalf), the end
    of an episode writes it.

    The action is an index into the fixed layout `layout()["actions"]`; `obs["action_mask"]`
    marks the legal ones. An illegal index raises `ValueError`.
    """

    metadata = {"render_modes": []}

    def __init__(self, config: Optional[dict] = None):
        config = dict(config or {})
        known_keys(config, CONFIG_KEYS, "Sts2Env")
        self.mode: str = config.get("mode", "run")
        if self.mode not in ("run", "combat"):
            raise ValueError(f"mode is 'run' or 'combat', not {self.mode!r}")
        self.characters = character_names(config.get("characters", CHARACTERS), "characters")
        self.ascension = ascension_range(config.get("ascension", 0))
        scenario = scenario_spec(config.get("scenario"))
        if scenario is None and self.mode == "combat":
            scenario = scenarios.starter_vs_act_encounters(characters=self.characters, ascension=self.ascension[0])
        self.scenario = scenario
        self.reward_fn = reward_function(config.get("reward_fn", rewards.sparse))
        self.max_steps: int = positive_int(config.get("max_steps", 10_000), "max_steps")
        self.auto_single_action: bool = flag(config.get("auto_single_action", True), "auto_single_action")
        self.guard = ReopenGuard() if flag(config.get("guard_reopen", False), "guard_reopen") else None
        self._needs_events = bool(getattr(self.reward_fn, "needs_events", False))

        self.observation_space = observation_space()
        self.action_space = spaces.Discrete(_LAYOUT["actions"]["n"])
        self.sim = Sts2Sim()
        self._steps = 0
        self._overflow = 0
        #: A `sts2rl.record.RunRecorder`, or None.
        self.recorder = None

    # ---- gym API

    def reset(self, *, seed: Optional[int] = None, options: Optional[dict] = None):
        super().reset(seed=seed)
        if self.recorder is not None and self.sim._sim is not None:
            # An episode cut short by this reset is written as it stands (truncated).
            self.recorder.end(self.sim)
        rng = self.np_random
        game_seed = f"{int(rng.integers(0, 2**62)):X}"
        scenario = None
        if self.mode == "run":
            character = self.characters[int(rng.integers(len(self.characters)))]
            ascension = int(rng.integers(self.ascension[0], self.ascension[1] + 1))
            self.sim.reset(game_seed, character, ascension)
        else:
            scenario = self.scenario(rng) if callable(self.scenario) else self.scenario
            self.sim.reset(game_seed, mode="combat", scenario=scenario)
        self.sim.log_enabled = self._needs_events
        if self.recorder is not None:
            self.recorder.begin(self.sim, scenario)
        self._steps = 0
        self._overflow = 0
        if self.guard is not None:
            self.guard.reset()
        self._advance()
        if self.recorder is not None and self.sim.done:
            self.recorder.end(self.sim)
        obs = self._observe()
        return obs, self._info()

    def step(self, action):
        before = self.sim.stats()
        self._take(int(action))
        self._steps += 1
        self._advance()
        terminated = self.sim.done
        truncated = not terminated and self._steps >= self.max_steps
        if self.recorder is not None and (terminated or truncated):
            self.recorder.end(self.sim)
        after = self.sim.stats()
        info = rewards.StepInfo(before, after, terminated, truncated, self.sim.victory, self.sim.events() if self._needs_events else None)
        reward = float(self.reward_fn(info))
        return self._observe(), reward, terminated, truncated, self._info(after)

    # ---- internals

    def _advance(self) -> None:
        """Takes the decisions that are not decisions: a single legal action, or (a state the
        action layout cannot express, which its caps make all but unreachable) none numbered."""
        while not self.sim.done:
            # The game's own legal actions, not the guard's: an option the guard narrowed the
            # screen down to is still the agent's to take.
            legal = self.sim.legal_action_indices()
            if len(legal) == 1 and self.auto_single_action:
                self._take(legal[0])
            elif not legal:
                action = self.sim.legal_actions()[0]
                if self.guard is not None:
                    self.guard.step_action(self.sim, 0, action)
                else:
                    self.sim.step(action)
            else:
                return

    def _take(self, index: int) -> None:
        if self.guard is None:
            self.sim.step_index(index)
            return
        if not self.guard.allowed(self.sim, 0, index):
            raise ValueError(f"action {index} is masked by guard_reopen")
        self.guard.step(self.sim, 0, index)

    def _observe(self) -> dict:
        arrays, overflow = self.sim.encode()
        self._overflow += overflow
        mask = self.sim.action_mask()
        arrays["action_mask"] = self.guard.mask(self.sim, 0, mask) if self.guard is not None else mask
        return arrays

    def _info(self, stats: Optional[dict] = None) -> dict[str, Any]:
        info = dict(stats if stats is not None else self.sim.stats())
        info["context"] = self.sim.context
        info["steps"] = self._steps
        #: Entities that did not fit the tensors so far this episode (0 unless a cap is exceeded).
        info["overflow"] = self._overflow
        return info
