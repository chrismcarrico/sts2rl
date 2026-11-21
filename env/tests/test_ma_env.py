"""Co-op: the per-player simulator surface and the multi-agent environment."""

import numpy as np
import pytest

from sts2rl import Sts2Sim, layout


def test_coop_sim_per_player_views():
    sim = Sts2Sim().reset(seed="COOPPY", characters=["Ironclad", "Silent"])
    assert sim.players == 2
    acting = sim.acting_players()
    assert acting == [0]  # Neow, player 0 first
    obs0 = sim.observation(0)
    obs1 = sim.observation(1)
    assert obs0["global"]["player"] == 0 and obs1["global"]["player"] == 1
    assert obs0["global"]["character"] == "Ironclad" and obs1["global"]["character"] == "Silent"
    assert obs0["choice"] is not None and obs1["choice"] is None  # the choice is player 0's
    assert [t["player"] for t in obs0["teammates"]] == [1]
    assert sim.legal_actions(1) == []
    with pytest.raises(ValueError):
        sim.observation(2)


def test_coop_combat_actions_are_numbered_per_player():
    sim = Sts2Sim().reset(seed="COOPFIGHT", mode="combat", scenario={"encounter": "NibbitsWeak"}, characters=["Ironclad", "Defect"])
    assert sim.acting_players() == [0, 1]
    n = layout()["actions"]["n"]
    for p in (0, 1):
        mask = sim.action_mask(p)
        assert mask.shape == (n,)
        assert set(np.flatnonzero(mask)) == set(sim.legal_action_indices(p))
        arrays, overflow = sim.encode(p)
        assert overflow == 0
        assert arrays["teammates_feats"][0, 0] == 1.0  # the other player is present
    end_turn = sim.index_of_action(sim.legal_actions(0)[-1], 0)
    sim.step_index(end_turn, 0)
    assert sim.acting_players() == [1]


@pytest.mark.parametrize("schedule", ["round_robin", "sequential", "random"])
def test_ma_env_plays_whole_runs(schedule):
    from sts2rl.ma_env import Sts2MultiAgentEnv

    env = Sts2MultiAgentEnv({"players": 2, "schedule": schedule, "max_steps": 3000})
    rng = np.random.default_rng(0)
    obs, infos = env.reset(seed=1)
    steps = 0
    while True:
        assert len(obs) == 1, "exactly one agent acts at a time"
        (aid, o), = obs.items()
        assert aid in env.agents
        assert env.observation_spaces[aid].contains(o)
        legal = np.flatnonzero(o["action_mask"])
        obs, rew, terms, truncs, infos = env.step({aid: int(rng.choice(legal))})
        assert set(rew) == set(env.agents) and len(set(rew.values())) == 1, "a team reward"
        steps += 1
        if terms["__all__"] or truncs["__all__"]:
            break
    assert steps > 10


def test_ma_env_combat_mode_and_fixed_party():
    from sts2rl.ma_env import Sts2MultiAgentEnv

    env = Sts2MultiAgentEnv({"mode": "combat", "party": ["Silent", "Regent", "Necrobinder"], "scenario": {"encounter": "NibbitsWeak"}})
    obs, _ = env.reset(seed=3)
    assert env.agents == ["p0", "p1", "p2"]
    rng = np.random.default_rng(3)
    seen = set()
    for _ in range(2000):
        (aid, o), = obs.items()
        seen.add(aid)
        obs, rew, terms, truncs, _ = env.step({aid: int(rng.choice(np.flatnonzero(o["action_mask"])))})
        if terms["__all__"] or truncs["__all__"]:
            break
    assert seen == {"p0", "p1", "p2"}
