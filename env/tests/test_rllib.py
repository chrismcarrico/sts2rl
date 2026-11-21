import math

import numpy as np
import pytest

torch = pytest.importorskip("torch")
pytest.importorskip("ray")


def test_module_masks_illegal_actions():
    from ray.rllib.core.columns import Columns

    from sts2rl import Sts2Env
    from sts2rl.rllib import Sts2RLModule

    env = Sts2Env({"mode": "combat"})
    module = Sts2RLModule(observation_space=env.observation_space, action_space=env.action_space, model_config={"embed_dim": 16, "hidden_dim": 64})
    obs_list = [env.reset(seed=s)[0] for s in range(3)]
    batch = {Columns.OBS: {k: torch.as_tensor(np.stack([o[k] for o in obs_list])) for k in obs_list[0]}}
    out = module.forward_inference(batch)
    logits = out[Columns.ACTION_DIST_INPUTS]
    assert logits.shape == (3, env.action_space.n) and torch.isfinite(logits).all()
    mask = batch[Columns.OBS]["action_mask"].bool()
    assert (logits[mask] > -1e30).all() and (logits[~mask] < -1e30).all()
    assert mask[torch.arange(3), logits.argmax(dim=-1)].all()
    values = module.compute_values(batch)
    assert values.shape == (3,) and torch.isfinite(values).all()


@pytest.mark.slow
def test_ppo_trains_for_two_iterations():
    import ray

    from sts2rl.rllib.ppo import build_config

    ray.init(num_cpus=2, include_dashboard=False, ignore_reinit_error=True)
    try:
        algo = build_config(mode="combat", env_runners=1, train_batch=600).build_algo()
        for _ in range(2):
            result = algo.train()
        learner = result["learners"]["default_policy"]
        for key in ("total_loss", "policy_loss", "vf_loss"):
            assert math.isfinite(float(learner[key])), (key, learner[key])
        assert result["num_env_steps_sampled_lifetime"] >= 1200
        assert math.isfinite(float(result["env_runners"]["episode_return_mean"]))
        algo.stop()
    finally:
        ray.shutdown()


@pytest.mark.slow
def test_coop_ppo_trains_for_two_iterations():
    import ray

    from sts2rl.rllib.ppo import build_ma_config

    ray.init(num_cpus=2, include_dashboard=False, ignore_reinit_error=True)
    try:
        algo = build_ma_config(mode="combat", players=2, env_runners=1, train_batch=600).build_algo()
        for _ in range(2):
            result = algo.train()
        learner = result["learners"]["shared"]
        for key in ("total_loss", "policy_loss", "vf_loss"):
            assert math.isfinite(float(learner[key])), (key, learner[key])
        algo.stop()
    finally:
        ray.shutdown()
