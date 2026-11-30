"""Recording episodes as run logs for the dashboard (`dashboard/`), with what the policy thought.

A batch is written in the same layout as `sts2-runlog run` (`runlogs/<name>/`: `manifest.json`,
`index.jsonl`, `runs/<id>.json.gz`). Every engine step of an episode is recorded; the steps the
policy chose also carry its action probabilities and value estimate.

    rec = RunRecorder("runlogs", "ppo-combat", policy={"name": "ppo", "kind": "agent"})
    env = Sts2Env({"mode": "combat"})
    env.recorder = rec                     # each reset starts a run, each episode end writes it
    obs, info = env.reset(seed=0)
    ...
    rec.act(env.sim, probs, value)          # before each env.step: what the policy thought
    obs, reward, terminated, truncated, info = env.step(action)
    ...
    rec.close()

A combat-mode episode (a staged fight) is recorded with a `scenario` augment holding its setup;
it affects `run`, since there is no run around the fight.
"""

from __future__ import annotations

import json
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, Mapping, Optional, Sequence

from sts2rl import _native


def _git_sha() -> Optional[str]:
    try:
        out = subprocess.run(["git", "rev-parse", "--short", "HEAD"], capture_output=True, text=True, check=True, cwd=Path(__file__).parent)
        return out.stdout.strip() or None
    except (OSError, subprocess.CalledProcessError):
        return None


def _jsonable(x: Any) -> Any:
    """`x` as plain JSON values (tuples become lists, numpy numbers become Python ones)."""
    return json.loads(json.dumps(x, default=lambda o: o.item() if hasattr(o, "item") else str(o)))


def scenario_augment(scenario: Mapping[str, Any]) -> dict:
    """The augment that marks a staged fight, with its setup."""
    return {"name": "scenario", "params": _jsonable(dict(scenario)), "affects": ["run"]}


class RunRecorder:
    """Writes a batch of recorded episodes.

    `policy` is `{"name", "kind", "details"}` (`kind`: `"agent"` for a trained policy). `spec`
    describes the batch for its manifest (characters, ascensions, mode, ...); missing fields get
    neutral defaults.
    """

    def __init__(
        self,
        out_dir: str | Path,
        name: str,
        policy: Mapping[str, Any],
        *,
        runs: int = 0,
        players: int = 1,
        characters: Sequence[str] = (),
        ascensions: Sequence[int] = (0,),
        max_steps: int = 0,
        first_seed: int = 0,
        force: bool = False,
    ):
        self.name = name
        self.policy = _jsonable(dict(policy))
        manifest = {
            "schema_version": _native.RUNLOG_SCHEMA_VERSION,
            "batch_id": name,
            "created_unix": int(time.time()),
            "git_sha": _git_sha(),
            "command": list(sys.argv),
            "policy": self.policy["name"],
            "spec": {
                "runs": runs,
                "first_seed": first_seed,
                "seed_prefix": "",
                "players": players,
                "characters": list(characters),
                "ascensions": list(ascensions),
                "max_steps": max_steps,
                "max_run_secs": 0.0,
                "augments": [],
            },
            "status": {"finished": False, "completed": 0, "crashed": [], "wall_s": 0.0},
        }
        self.dir = Path(out_dir) / name
        self.writer = _native.RunLogWriter(str(self.dir), manifest, force)
        self.next_id = first_seed
        self.started = time.time()
        self.written = 0

    def begin(self, sim, scenario: Optional[Mapping[str, Any]] = None) -> int:
        """Starts recording `sim` (a fresh game, before any step) as the next run; returns its id."""
        native = sim.native if hasattr(sim, "native") else sim
        augments = [scenario_augment(scenario)] if scenario is not None else []
        run_id = self.next_id
        self.next_id += 1
        native.record_start(self.name, run_id, self.policy, augments)
        return run_id

    @staticmethod
    def act(sim, probs: Optional[Sequence[float]] = None, value: Optional[float] = None, extra: Optional[Mapping[str, Any]] = None, player: Optional[int] = None) -> None:
        """What the policy thinks of the step about to be taken: `probs` over the action layout
        (as the env's action space), a `value` estimate, anything else in `extra`. In co-op, pass
        the acting `player`: the output then goes to that player's next step."""
        native = sim.native if hasattr(sim, "native") else sim
        p = None if probs is None else [float(x) for x in probs]
        native.set_policy_output(p, None if value is None else float(value), None if extra is None else _jsonable(dict(extra)), None if player is None else int(player))

    def end(self, sim) -> bool:
        """Writes `sim`'s run if it is being recorded; returns whether it was."""
        native = sim.native if hasattr(sim, "native") else sim
        if not native.recording:
            return False
        self.writer.add(native)
        self.written += 1
        return True

    def close(self) -> int:
        """Marks the batch finished; returns how many runs were written."""
        return self.writer.finish(time.time() - self.started)
