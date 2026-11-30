"""PPO on `Sts2Env` (or, with `--players N`, on co-op `Sts2MultiAgentEnv` with one shared policy)
with RLlib's new API stack.

    uv run python examples/train_ppo.py --iterations 20 --mode combat
    uv run python examples/train_ppo.py --iterations 20 --mode combat --players 2
    uv run python examples/train_ppo.py --iterations 20 --mode combat --save /tmp/ppo-combat

`--save DIR` writes a checkpoint at the end; `examples/record_agent.py --checkpoint DIR` plays it
and records its episodes for the dashboard.
"""

from __future__ import annotations

import argparse

from pathlib import Path

from sts2rl.rllib.ppo import build_config, build_ma_config


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--mode", choices=["run", "combat"], default="combat")
    p.add_argument("--iterations", type=int, default=5)
    p.add_argument("--env-runners", type=int, default=2)
    p.add_argument("--gpus", type=int, default=0)
    p.add_argument("--train-batch", type=int, default=4000)
    p.add_argument("--players", type=int, default=1, help="2 to 4: co-op, one shared policy for every player")
    p.add_argument("--save", type=Path, help="write a checkpoint to this directory at the end")
    args = p.parse_args()

    if args.players > 1:
        config = build_ma_config(args.mode, args.players, args.env_runners, args.gpus, args.train_batch)
    else:
        config = build_config(args.mode, args.env_runners, args.gpus, args.train_batch)
    algo = config.build_algo()
    for i in range(args.iterations):
        result = algo.train()
        runners = result.get("env_runners", {})
        print(f"iter {i + 1}: return {runners.get('episode_return_mean')}  length {runners.get('episode_len_mean')}  steps {result.get('num_env_steps_sampled_lifetime')}")
    if args.save:
        args.save.mkdir(parents=True, exist_ok=True)
        algo.save(str(args.save.resolve()))
        print(f"checkpoint: {args.save.resolve()}")
    algo.stop()


if __name__ == "__main__":
    main()
