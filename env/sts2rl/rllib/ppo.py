"""A PPO configuration for `Sts2Env` on RLlib's new API stack.

A wiring baseline: small defaults that start quickly, not tuned to learn well.
"""

from __future__ import annotations

from ray.rllib.algorithms.ppo import PPOConfig
from ray.rllib.core.rl_module.multi_rl_module import MultiRLModuleSpec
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


def build_ma_config(
    mode: str = "combat",
    players: int = 2,
    env_runners: int = 2,
    gpus: int = 0,
    train_batch: int = 4000,
    env_config: dict | None = None,
) -> PPOConfig:
    """PPO for `Sts2MultiAgentEnv`: every player is played by one shared policy (`"shared"`)."""
    from sts2rl.ma_env import Sts2MultiAgentEnv

    register_env("sts2_coop", lambda cfg: Sts2MultiAgentEnv(cfg))
    cfg = {"mode": mode, "players": players}
    if mode == "combat":
        cfg["reward_fn"] = rewards.hp_delta()
    cfg.update(env_config or {})
    module = RLModuleSpec(module_class=Sts2RLModule, model_config={"embed_dim": 32, "hidden_dim": 256})
    return (
        PPOConfig()
        .api_stack(enable_rl_module_and_learner=True, enable_env_runner_and_connector_v2=True)
        # RLlib's checker steps with unmasked random actions, which the environment rejects.
        .environment("sts2_coop", env_config=cfg, disable_env_checking=True)
        .multi_agent(policies={"shared"}, policy_mapping_fn=lambda agent_id, episode, **kw: "shared")
        .env_runners(num_env_runners=env_runners)
        .learners(num_gpus_per_learner=gpus)
        .rl_module(rl_module_spec=MultiRLModuleSpec(rl_module_specs={"shared": module}))
        .training(train_batch_size_per_learner=train_batch, minibatch_size=min(512, train_batch), num_epochs=4, lr=3e-4, gamma=0.999, entropy_coeff=0.01)
    )
