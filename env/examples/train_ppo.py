"""PPO on `Sts2Env` with RLlib's new API stack.

    uv run python examples/train_ppo.py --iterations 20 --mode combat
"""

from __future__ import annotations

import argparse

from sts2rl.rllib.ppo import build_config


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--mode", choices=["run", "combat"], default="combat")
    p.add_argument("--iterations", type=int, default=5)
    p.add_argument("--env-runners", type=int, default=2)
    p.add_argument("--gpus", type=int, default=0)
    p.add_argument("--train-batch", type=int, default=4000)
    args = p.parse_args()

    algo = build_config(args.mode, args.env_runners, args.gpus, args.train_batch).build_algo()
    for i in range(args.iterations):
        result = algo.train()
        runners = result.get("env_runners", {})
        print(f"iter {i + 1}: return {runners.get('episode_return_mean')}  length {runners.get('episode_len_mean')}  steps {result.get('num_env_steps_sampled_lifetime')}")
    algo.stop()


if __name__ == "__main__":
    main()
