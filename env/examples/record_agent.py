"""Plays an agent and records its episodes as run logs for the dashboard (`dashboard/`), with its
action probabilities and value estimate at every decision.

    uv run python examples/train_ppo.py --mode combat --iterations 20 --save /tmp/ppo-combat
    uv run python examples/record_agent.py --checkpoint /tmp/ppo-combat --mode combat --runs 50 --name ppo-combat
    uv run python examples/record_agent.py --random --mode run --runs 50 --name uniform-run

Actions are sampled from the agent's distribution (as in training); `--greedy` takes the most
likely one. `--random` plays a uniform agent over the legal actions instead of a checkpoint, as a
baseline. Batches go to `runlogs/<name>/` at the repository root (see `--out`).
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path
from typing import Optional

import numpy as np

from sts2rl.gym_env import Sts2Env
from sts2rl.record import RunRecorder
from sts2rl.sim import CHARACTERS

REPO = Path(__file__).resolve().parents[2]


def load_module(checkpoint: Path):
    """The policy's RLModule from an RLlib checkpoint (an algorithm's, or the module's own)."""
    from ray.rllib.core.rl_module.rl_module import RLModule

    for path in (checkpoint / "learner_group" / "learner" / "rl_module" / "default_policy", checkpoint / "learner_group" / "learner" / "rl_module", checkpoint):
        if not path.exists():
            continue
        try:
            module = RLModule.from_checkpoint(str(path))
        except Exception:  # noqa: BLE001 - try the next layout
            continue
        # A multi-module holds the single policy under its default id.
        if hasattr(module, "keys") and "default_policy" in module.keys():
            module = module["default_policy"]
        return module
    from ray.rllib.algorithms.algorithm import Algorithm

    return Algorithm.from_checkpoint(str(checkpoint)).get_module()


class CheckpointAgent:
    """Action probabilities (over the action layout) and a value estimate from a trained module."""

    def __init__(self, checkpoint: Path):
        import torch
        from ray.rllib.core.columns import Columns

        self.torch = torch
        # One observation at a time: spreading each small forward pass over every core is slower.
        torch.set_num_threads(1)
        self.obs_key = Columns.OBS
        self.logits_key = Columns.ACTION_DIST_INPUTS
        self.module = load_module(checkpoint)
        self.module.eval()

    def __call__(self, obs: dict) -> tuple[np.ndarray, Optional[float]]:
        torch = self.torch
        batch = {self.obs_key: {k: torch.as_tensor(np.asarray(v))[None] for k, v in obs.items()}}
        with torch.no_grad():
            out = self.module.forward_inference(batch)
            probs = torch.softmax(out[self.logits_key].float(), dim=-1)[0].numpy()
            value = None
            if hasattr(self.module, "compute_values"):
                value = float(self.module.compute_values(batch).reshape(-1)[0])
        return probs, value


class RandomAgent:
    """Uniform over the legal actions; no value estimate."""

    def __call__(self, obs: dict) -> tuple[np.ndarray, Optional[float]]:
        mask = np.asarray(obs["action_mask"], dtype=np.float64)
        return mask / mask.sum(), None


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    who = p.add_mutually_exclusive_group(required=True)
    who.add_argument("--checkpoint", type=Path, help="an RLlib checkpoint directory (train_ppo.py --save)")
    who.add_argument("--random", action="store_true", help="a uniform agent over the legal actions")
    p.add_argument("--mode", choices=["run", "combat"], default="combat")
    p.add_argument("--runs", type=int, default=20)
    p.add_argument("--characters", default=",".join(CHARACTERS), help="comma-separated (default: all)")
    p.add_argument("--ascension", type=int, default=0)
    p.add_argument("--greedy", action="store_true", help="take the most likely action instead of sampling")
    p.add_argument("--seed", type=int, default=0, help="episode i uses seed SEED + i")
    p.add_argument("--max-steps", type=int, default=10_000, help="agent decisions per episode before it is cut short")
    p.add_argument("--name", help="batch name (default: from the agent and mode)")
    p.add_argument("--out", type=Path, default=REPO / "runlogs")
    p.add_argument("--force", action="store_true", help="overwrite the batch if it exists")
    args = p.parse_args()

    characters = [c.strip() for c in args.characters.split(",") if c.strip()]
    if args.random:
        agent, policy_name, details = RandomAgent(), "uniform", {"agent": "uniform over the legal actions"}
    else:
        agent = CheckpointAgent(args.checkpoint)
        policy_name = args.checkpoint.resolve().name
        details = {"checkpoint": str(args.checkpoint.resolve()), "algorithm": "PPO"}
    details["greedy"] = args.greedy
    details["mode"] = args.mode
    name = args.name or f"{policy_name}-{args.mode}{'-greedy' if args.greedy else ''}"

    rec = RunRecorder(
        args.out,
        name,
        {"name": policy_name, "kind": "agent", "details": details},
        runs=args.runs,
        characters=characters,
        ascensions=[args.ascension],
        max_steps=args.max_steps,
        first_seed=args.seed,
        force=args.force,
    )
    env = Sts2Env({"mode": args.mode, "characters": characters, "ascension": args.ascension, "max_steps": args.max_steps})
    env.recorder = rec
    rng = np.random.default_rng(args.seed)
    start = time.time()
    print(f"recording {args.runs} {args.mode} episodes of {policy_name} into {rec.dir}")
    for i in range(args.runs):
        obs, _ = env.reset(seed=args.seed + i)
        done = env.sim.done
        while not done:
            probs, value = agent(obs)
            probs = np.where(np.asarray(obs["action_mask"]) > 0, probs, 0.0).astype(np.float64)
            probs = probs / probs.sum()
            action = int(np.argmax(probs)) if args.greedy else int(rng.choice(len(probs), p=probs))
            rec.act(env.sim, probs, value)
            obs, _, terminated, truncated, _ = env.step(action)
            done = terminated or truncated
        print(f"\r{i + 1}/{args.runs} episodes", end="", flush=True)
    print()
    written = rec.close()
    runs = [json.loads(line) for line in (rec.dir / "index.jsonl").read_text().splitlines() if line.strip()]
    wins = sum(r["summary"]["outcome"] == "victory" for r in runs)
    floor = sum(r["summary"]["floor"] for r in runs) / max(1, len(runs))
    print(f"{rec.dir}: {written} runs, {wins} wins, avg floor {floor:.1f}, {time.time() - start:.1f}s")


if __name__ == "__main__":
    main()
