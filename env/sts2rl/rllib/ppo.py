"""A PPO configuration for `Sts2Env` on RLlib's new API stack.

A wiring baseline: small defaults that start quickly, not tuned to learn well.
"""

from __future__ import annotations

from ray.rllib.algorithms.ppo import PPOConfig
from ray.rllib.core.rl_module.rl_module import RLModuleSpec
from ray.tune.registry import register_env

from sts2rl import rewards
from sts2rl.gym_env import Sts2Env
from sts2rl.rllib.module import Sts2RLModule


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
