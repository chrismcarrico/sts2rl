"""PPO on `Sts2Env` with RLlib's new API stack.

    uv run python examples/train_ppo.py --iterations 20 --mode combat

This is a wiring example: defaults are small so that it starts quickly, not tuned to learn well.
"""

from __future__ import annotations

import argparse

from ray.rllib.algorithms.ppo import PPOConfig
from ray.rllib.core.rl_module.rl_module import RLModuleSpec
from ray.tune.registry import register_env

from sts2rl import Sts2Env, rewards
from sts2rl.rllib import Sts2RLModule


def build_config(mode: str = "combat", env_runners: int = 2, gpus: int = 0, train_batch: int = 4000) -> PPOConfig:
    register_env("sts2", lambda cfg: Sts2Env(cfg))
    env_config = {"mode": mode}
    if mode == "combat":
        env_config["reward_fn"] = rewards.hp_delta()
    return (
        PPOConfig()
        .api_stack(enable_rl_module_and_learner=True, enable_env_runner_and_connector_v2=True)
        .environment("sts2", env_config=env_config)
        .env_runners(num_env_runners=env_runners)
        .learners(num_gpus_per_learner=gpus)
        .rl_module(rl_module_spec=RLModuleSpec(module_class=Sts2RLModule, model_config={"embed_dim": 32, "hidden_dim": 256}))
        .training(train_batch_size_per_learner=train_batch, minibatch_size=min(512, train_batch), num_epochs=4, lr=3e-4, gamma=0.999, entropy_coeff=0.01)
    )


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
