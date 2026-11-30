"""Co-op Slay the Spire 2 as an RLlib `MultiAgentEnv`: one agent per player.

Agents are `"p0"`, `"p1"`, ... (player slots). The game is turn-based at the level of single
decisions: at every step exactly one agent — chosen among the players the game waits on by the
`schedule` — gets an observation and must act. The observation and action layout are the
single-agent `Sts2Env` ones, seen from that agent's player (its own hand, relics and potions; the
others under `teammates`; teammate targets numbered after the enemies).

The reward is a team reward: every agent receives the same value at every step (RLlib accumulates
the reward of agents that did not act until their next observation).
"""

from __future__ import annotations

from typing import Any, Optional

import numpy as np
from gymnasium import spaces
from ray.rllib.env.multi_agent_env import MultiAgentEnv

from sts2rl import rewards
from sts2rl.config import ascension_range, character_names, flag, known_keys, positive_int, reward_function, scenario_spec
from sts2rl.guard import ReopenGuard
from sts2rl.gym_env import observation_space
from sts2rl.sim import CHARACTERS, Sts2Sim, layout

_LAYOUT = layout()
SCHEDULES = ("round_robin", "sequential", "random")
CONFIG_KEYS = frozenset({"players", "party", "characters", "ascension", "mode", "scenario", "reward_fn", "schedule", "max_steps", "auto_single_action", "guard_reopen"})


def agent_id(player: int) -> str:
    return f"p{player}"


class Sts2MultiAgentEnv(MultiAgentEnv):
    """Config (a dict, as RLlib's `env_config`; all optional; another key raises `ValueError`):

    - `players`: party size, 2 to 4 (default 2).
    - `party`: a fixed list of character names, one per player (sets `players`); otherwise each
      player's character is sampled from `characters` (default: all five).
    - `ascension`: an int, or `(low, high)` to sample from inclusively (default 0).
    - `mode`: `"run"` (default) or `"combat"` (one co-op fight against `scenario`, a dict with an
      `encounter` or `monsters`, or a function of a `numpy` generator returning one).
    - `reward_fn`: see `sts2rl.rewards`; it sees the party's stats (`hp` / `max_hp` summed over the
      players, the rest as player 0's `stats()`) and the outcome (default: `rewards.sparse`).
    - `schedule`: who acts when several players can — `"round_robin"` (default: the next acting
      player after the last one), `"sequential"` (the same player while they can act) or
      `"random"`.
    - `max_steps`: decisions per episode before it is truncated (default 20,000).
    - `auto_single_action`: when the scheduled player has one legal action, take it (default true).
    - `guard_reopen`: per player, mask an option of a room screen that opened a selection the
      player then backed out of with nothing changed, until the screen is left (see
      `sts2rl.guard`; default false).
    """

    def __init__(self, config: Optional[dict] = None):
        super().__init__()
        config = dict(config or {})
        known_keys(config, CONFIG_KEYS, "Sts2MultiAgentEnv")
        party = config.get("party")
        self.party: Optional[tuple] = character_names(party, "party") if party is not None else None
        if "players" in config:
            positive_int(config["players"], "players")
        if self.party and "players" in config and int(config["players"]) != len(self.party):
            raise ValueError(f"players={config['players']} but the party has {len(self.party)} characters")
        self.n_players: int = len(self.party) if self.party else int(config.get("players", 2))
        if not 2 <= self.n_players <= 4:
            raise ValueError("a party is 2..4 players")
        self.characters = character_names(config.get("characters", CHARACTERS), "characters")
        self.ascension = ascension_range(config.get("ascension", 0))
        self.mode: str = config.get("mode", "run")
        if self.mode not in ("run", "combat"):
            raise ValueError(f"mode is 'run' or 'combat', not {self.mode!r}")
        self.scenario = scenario_spec(config.get("scenario"))
        if self.mode == "combat" and self.scenario is None:
            self.scenario = {"encounter": "NibbitsWeak"}
        self.reward_fn = reward_function(config.get("reward_fn", rewards.sparse))
        self._needs_events = bool(getattr(self.reward_fn, "needs_events", False))
        self.schedule: str = config.get("schedule", "round_robin")
        if self.schedule not in SCHEDULES:
            raise ValueError(f"schedule is one of {SCHEDULES}")
        self.max_steps: int = positive_int(config.get("max_steps", 20_000), "max_steps")
        self.auto_single_action: bool = flag(config.get("auto_single_action", True), "auto_single_action")
        self.guard = ReopenGuard() if flag(config.get("guard_reopen", False), "guard_reopen") else None

        self.agents = self.possible_agents = [agent_id(p) for p in range(self.n_players)]
        obs_space = observation_space()
        act_space = spaces.Discrete(_LAYOUT["actions"]["n"])
        self.observation_spaces = {a: obs_space for a in self.agents}
        self.action_spaces = {a: act_space for a in self.agents}
        self.sim = Sts2Sim()
        self._rng = np.random.default_rng()
        self._current: Optional[int] = None
        self._last: int = -1
        self._steps = 0
        #: A `sts2rl.record.RunRecorder`, or None. Call `recorder.act(env.sim, ...)` before
        #: `step` to attach the acting agent's policy output to its step.
        self.recorder = None

    # ---- RLlib API

    def reset(self, *, seed: Optional[int] = None, options: Optional[dict] = None):
        if seed is not None:
            self._rng = np.random.default_rng(seed)
        if self.recorder is not None and self.sim._sim is not None:
            # An episode cut short by this reset is written as it stands (truncated).
            self.recorder.end(self.sim)
        scenario = None
        game_seed = f"{int(self._rng.integers(0, 2**62)):X}"
        if self.party:
            party = list(self.party)
        else:
            party = [self.characters[int(self._rng.integers(len(self.characters)))] for _ in range(self.n_players)]
        ascension = int(self._rng.integers(self.ascension[0], self.ascension[1] + 1))
        if self.mode == "run":
            self.sim.reset(game_seed, ascension=ascension, characters=party)
        else:
            scenario = self.scenario(self._rng) if callable(self.scenario) else dict(self.scenario)
            scenario.setdefault("ascension", ascension)
            self.sim.reset(game_seed, mode="combat", scenario=scenario, characters=party)
        self.sim.log_enabled = self._needs_events
        if self.recorder is not None:
            self.recorder.begin(self.sim, scenario)
        self._steps = 0
        self._last = -1
        if self.guard is not None:
            self.guard.reset()
        self._advance()
        if self.recorder is not None and self._current is None:
            self.recorder.end(self.sim)
        return self._obs(), self._infos()

    def step(self, action_dict: dict):
        if self._current is None:
            raise RuntimeError("the episode is over; call reset()")
        aid = agent_id(self._current)
        if aid not in action_dict:
            raise ValueError(f"expected an action for {aid}, got {sorted(action_dict)}")
        before = self._team_stats()
        self._take(self._current, int(action_dict[aid]))
        self._last = self._current
        self._steps += 1
        self._advance()
        terminated = self._current is None
        truncated = not terminated and self._steps >= self.max_steps
        if self.recorder is not None and (terminated or truncated):
            self.recorder.end(self.sim)
        after = self._team_stats()
        info = rewards.StepInfo(before, after, terminated, truncated, self.sim.victory, self.sim.events() if self._needs_events else None)
        r = float(self.reward_fn(info))
        rew = {a: r for a in self.agents}
        done = terminated or truncated
        terms = {a: terminated for a in self.agents}
        terms["__all__"] = terminated
        truncs = {a: truncated for a in self.agents}
        truncs["__all__"] = truncated
        if terminated:
            obs, infos = {}, {}
        elif truncated:
            # RLlib bootstraps a cut-off episode from every agent's last observation.
            obs = {agent_id(p): self._obs_of(p) for p in range(self.n_players)}
            infos = {agent_id(p): self._info_of(p) for p in range(self.n_players)}
            self._current = None
        else:
            obs, infos = self._obs(), self._infos()
        return obs, rew, terms, truncs, infos

    # ---- internals

    def _pick(self, acting: list[int]) -> int:
        if self.schedule == "random":
            return acting[int(self._rng.integers(len(acting)))]
        if self.schedule == "sequential" and self._last in acting:
            return self._last
        # Round robin: the first acting player after the last one, cyclically.
        later = [p for p in acting if p > self._last]
        return later[0] if later else acting[0]

    def _advance(self) -> None:
        """Schedules the next agent and takes the decisions that are not decisions."""
        while True:
            acting = self.sim.acting_players()
            if not acting:
                self._current = None
                return
            p = self._pick(acting)
            # The game's own legal actions, not the guard's: an option the guard narrowed the
            # screen down to is still the agent's to take.
            legal = self.sim.legal_action_indices(p)
            if len(legal) == 1 and self.auto_single_action:
                self._take(p, legal[0])
                self._last = p
            elif not legal:
                # A state the action layout cannot express (its caps make this all but unreachable).
                action = self.sim.legal_actions(p)[0]
                if self.guard is not None:
                    self.guard.step_action(self.sim, p, action)
                else:
                    self.sim.step(action, p)
                self._last = p
            else:
                self._current = p
                return

    def _team_stats(self) -> dict:
        """Player 0's `stats()` with `hp` and `max_hp` summed over the party."""
        stats = dict(self.sim.stats(0))
        per = [self.sim.stats(p) for p in range(self.n_players)]
        stats["hp"] = sum(s["hp"] for s in per)
        stats["max_hp"] = sum(s["max_hp"] for s in per)
        return stats

    def _take(self, p: int, index: int) -> None:
        if self.guard is None:
            self.sim.step_index(index, p)
            return
        if not self.guard.allowed(self.sim, p, index):
            raise ValueError(f"action {index} is masked by guard_reopen for player {p}")
        self.guard.step(self.sim, p, index)

    def _obs_of(self, p: int) -> dict:
        arrays, _ = self.sim.encode(p)
        mask = self.sim.action_mask(p)
        arrays["action_mask"] = self.guard.mask(self.sim, p, mask) if self.guard is not None else mask
        return arrays

    def _info_of(self, p: int) -> dict[str, Any]:
        info = dict(self.sim.stats(p))
        info["context"] = self.sim.context
        info["steps"] = self._steps
        return info

    def _obs(self) -> dict:
        return {agent_id(self._current): self._obs_of(self._current)}

    def _infos(self) -> dict[str, Any]:
        return {agent_id(self._current): self._info_of(self._current)}
