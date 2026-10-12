import numpy as np
import pytest
from gymnasium.utils.env_checker import check_env

import sts2rl
from sts2rl import Sts2Env, rewards, scenarios


def random_episode(env, rng, seed=None):
    obs, info = env.reset(seed=seed)
    total, steps = 0.0, 0
    while True:
        assert env.observation_space.contains(obs)
        legal = np.flatnonzero(obs["action_mask"])
        assert len(legal) > 0, "no legal action before the episode ended"
        obs, reward, terminated, truncated, info = env.step(int(rng.choice(legal)))
        total += reward
        steps += 1
        if terminated or truncated:
            assert env.observation_space.contains(obs)
            return total, steps, terminated, info


class LegalOnly(Sts2Env):
    """The checker samples the action space without the mask: redirect what is not legal."""

    def step(self, action):
        mask = self.sim.action_mask()
        if not mask[action]:
            action = int(np.flatnonzero(mask)[action % int(mask.sum())])
        return super().step(action)


@pytest.mark.parametrize("mode", ["run", "combat"])
def test_env_checker(mode):
    check_env(LegalOnly({"mode": mode}), skip_render_check=True)


def test_full_runs_with_sparse_reward():
    env = Sts2Env()
    rng = np.random.default_rng(0)
    seen = set()
    for seed in range(15):
        total, steps, terminated, info = random_episode(env, rng, seed)
        assert terminated and total in (1.0, -1.0) and total == (1.0 if info["victory"] else -1.0)
        assert info["overflow"] == 0 and info["steps"] == steps
        seen.add(env.sim.observation()["global"]["character"])
    assert len(seen) > 1, "characters are sampled"


def test_combat_mode():
    env = Sts2Env({"mode": "combat", "reward_fn": rewards.hp_delta()})
    rng = np.random.default_rng(1)
    outcomes = set()
    for seed in range(30):
        total, steps, terminated, info = random_episode(env, rng, seed)
        assert terminated and info["context"] in ("CombatOver", "GameOver") and info["floor"] == 1
        outcomes.add(info["victory"])
    assert outcomes == {True, False}


def test_fixed_scenario_and_characters():
    scenario = scenarios.fixed(character="Silent", encounter="NibbitsWeak")
    env = Sts2Env({"mode": "combat", "scenario": scenario})
    env.reset(seed=0)
    g = env.sim.observation()["global"]
    assert g["character"] == "Silent" and g["encounter"] == "NibbitsWeak"
    env = Sts2Env({"characters": ["Regent"], "ascension": (2, 4)})
    for seed in range(5):
        env.reset(seed=seed)
        g = env.sim.observation()["global"]
        assert g["character"] == "Regent" and 2 <= g["ascension"] <= 4


def test_reset_seed_reproduces_the_episode():
    a, b = Sts2Env(), Sts2Env()
    oa, _ = a.reset(seed=123)
    ob, _ = b.reset(seed=123)
    rng = np.random.default_rng(2)
    for _ in range(200):
        assert all(np.array_equal(oa[k], ob[k]) for k in oa)
        action = int(rng.choice(np.flatnonzero(oa["action_mask"])))
        oa, ra, ta, _, _ = a.step(action)
        ob, rb, tb, _, _ = b.step(action)
        assert (ra, ta) == (rb, tb)
        if ta:
            break
    assert a.sim.state_hash() == b.sim.state_hash()


def test_truncation_and_illegal_action():
    env = Sts2Env({"max_steps": 5})
    obs, _ = env.reset(seed=0)
    for i in range(5):
        obs, reward, terminated, truncated, info = env.step(int(np.flatnonzero(obs["action_mask"])[0]))
    assert truncated and not terminated and reward == 0.0
    obs, _ = env.reset(seed=0)
    with pytest.raises(ValueError):
        env.step(int(np.flatnonzero(obs["action_mask"] == 0)[0]))


def test_single_actions_are_taken_automatically():
    rng = np.random.default_rng(3)
    for auto in (True, False):
        env = Sts2Env({"auto_single_action": auto})
        obs, _ = env.reset(seed=9)
        singles = 0
        for _ in range(300):
            legal = np.flatnonzero(obs["action_mask"])
            singles += len(legal) == 1
            obs, _, terminated, _, _ = env.step(int(rng.choice(legal)))
            if terminated:
                break
        assert (singles == 0) if auto else (singles > 0)


def test_reward_function_gets_stats_and_events():
    seen = []

    def reward(info: rewards.StepInfo) -> float:
        seen.append(info)
        return 0.5

    reward.needs_events = True
    env = Sts2Env({"mode": "combat", "reward_fn": reward})
    obs, _ = env.reset(seed=4)
    _, r, *_ = env.step(int(np.flatnonzero(obs["action_mask"])[0]))
    assert r == 0.5 and len(seen) == 1
    assert isinstance(seen[0].events, list) and seen[0].events
    assert {"hp", "floor", "enemy_hp", "gold"} <= set(seen[0].before) and seen[0].before["in_combat"]


def test_encoding_matches_the_observation():
    env = Sts2Env({"mode": "combat", "scenario": scenarios.fixed(character="Ironclad", encounter="NibbitsWeak")})
    obs, _ = env.reset(seed=5)
    view = env.sim.observation()
    groups = {g["name"]: i for i, g in enumerate(sts2rl.layout()["groups"])}
    cards = sts2rl.names("card")
    hand = [cards[i - 1] for i in obs["hand_ids"][: len(view["hand"]), 0]]
    assert hand == [c["id"] for c in view["hand"]]
    assert obs["counts"][groups["hand"]] == len(view["hand"]) and not obs["hand_ids"][len(view["hand"]) :].any()
    monsters = sts2rl.names("monster")
    assert [monsters[i - 1] for i in obs["enemies_ids"][: len(view["enemies"]), 0]] == [e["monster"] for e in view["enemies"]]
    assert obs["global_feats"][0, 4] == pytest.approx(view["global"]["hp"] / 100)
