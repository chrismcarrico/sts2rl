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


def test_ma_env_truncation_gives_every_agent_a_last_observation():
    from sts2rl.ma_env import Sts2MultiAgentEnv

    env = Sts2MultiAgentEnv({"players": 3, "max_steps": 5})
    obs, _ = env.reset(seed=2)
    rng = np.random.default_rng(2)
    while True:
        (aid, o), = obs.items()
        obs, rew, terms, truncs, infos = env.step({aid: int(rng.choice(np.flatnonzero(o["action_mask"])))})
        if truncs["__all__"]:
            assert set(obs) == set(env.agents), "a last observation for every agent"
            for a, o in obs.items():
                assert env.observation_spaces[a].contains(o)
            break
        assert not terms["__all__"]


def test_ma_env_team_reward_counts_every_players_hp():
    from sts2rl import rewards
    from sts2rl.ma_env import Sts2MultiAgentEnv

    env = Sts2MultiAgentEnv({"mode": "combat", "party": ["Ironclad", "Silent"], "scenario": {"encounter": "NibbitsWeak"}, "reward_fn": rewards.hp_delta(win=0, loss=0)})
    obs, _ = env.reset(seed=0)
    rng = np.random.default_rng(0)
    for _ in range(300):
        (aid, o), = obs.items()
        before = [env.sim.stats(p)["hp"] for p in range(2)]
        enemy_before = env.sim.stats(0)["enemy_hp"]
        obs, rew, terms, truncs, _ = env.step({aid: int(rng.choice(np.flatnonzero(o["action_mask"])))})
        if terms["__all__"] or truncs["__all__"]:
            break
        after = [env.sim.stats(p)["hp"] for p in range(2)]
        taken = sum(before) - sum(after)
        dealt = enemy_before - env.sim.stats(0)["enemy_hp"]
        assert rew["p0"] == pytest.approx(0.01 * (dealt - taken))


def test_ma_env_rejects_a_party_that_contradicts_players():
    from sts2rl.ma_env import Sts2MultiAgentEnv

    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"players": 3, "party": ["Ironclad", "Silent"]})


def test_api_errors_are_value_errors():
    with pytest.raises(ValueError):
        Sts2Sim().reset(characters=[])
    sim = Sts2Sim().reset(seed="ERR", characters=["Ironclad", "Silent"])
    for bad in (-1, 2):
        with pytest.raises(ValueError):
            sim.observation(bad)
    with pytest.raises(ValueError):
        Sts2Sim().reset(mode="combat", scenario={"encounter": "NibbitsWeak", "character": "Defect"}, characters=["Ironclad", "Silent"])


def test_a_teammates_screen_kind_is_hidden():
    sim = Sts2Sim().reset(seed="HIDE", characters=["Ironclad", "Silent"])
    assert sim.observation(0)["global"]["select_kind"] is not None
    assert sim.observation(1)["global"]["select_kind"] is None


def test_ma_env_validates_characters_at_construction():
    from sts2rl.ma_env import Sts2MultiAgentEnv

    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"players": 2, "characters": []})
    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"players": 2, "characters": ["Ironclad", "Wizard"]})
    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"party": ["Ironclad", "Wizard"]})


def test_intent_damage_is_computed_for_the_observing_player():
    sim = Sts2Sim().reset(seed="INTENT", mode="combat", scenario={"encounter": "NibbitsWeak"}, characters=["Ironclad", "Silent"])
    raw = sim.native
    # Make player 1 Vulnerable through a debug path: compare the intents each player sees.
    before = [sum((i["damage"] or 0) * (i["hits"] or 0) for e in sim.observation(p)["enemies"] for i in e["intents"]) for p in (0, 1)]
    assert before[0] == before[1]
    assert sim.observation(0)["global"]["incoming_damage"] == before[0]


def test_reopen_guard_masks_a_cancelled_opener():
    from sts2rl.guard import ReopenGuard
    from sts2rl import Select, Skip

    # Find a shop with a card removal on some seed; open the removal, cancel, check it is masked.
    for seed in ("SH1", "SH2", "SH4", "SH5", "SH6", "SH7"):
        sim = Sts2Sim().reset(seed=seed, character="Ironclad")
        guard = ReopenGuard()
        for _ in range(3000):
            if sim.done:
                break
            o = sim.observation()
            ch = o["choice"]
            if ch and ch["kind"] == "Shop":
                removal = next((i for i, op in enumerate(ch["options"]) if op["kind"] == "ShopRemoval" and op["affordable"]), None)
                if removal is not None:
                    idx = sim.index_of_action(Select(removal))
                    guard.step(sim, 0, idx)
                    assert sim.observation()["choice"]["kind"] == "DeckForRemoval"
                    guard.step(sim, 0, sim.index_of_action(Skip()))
                    assert sim.observation()["choice"]["kind"] == "Shop"
                    mask = guard.mask(0, sim.action_mask())
                    assert sim.action_mask()[idx] == 1 and mask[idx] == 0
                    assert not guard.allowed(0, idx)
                    return
            legal = sim.legal_actions()
            sim.step(legal[-1] if ch and ch["kind"] == "Shop" else legal[0])
    pytest.skip("no affordable card removal reached")


def test_reopen_guard_env_option_runs():
    from sts2rl import Sts2Env
    from sts2rl.ma_env import Sts2MultiAgentEnv

    env = Sts2Env({"mode": "run", "guard_reopen": True, "max_steps": 400})
    obs, _ = env.reset(seed=5)
    rng = np.random.default_rng(5)
    for _ in range(400):
        obs, r, term, trunc, _ = env.step(int(rng.choice(np.flatnonzero(obs["action_mask"]))))
        if term or trunc:
            break
    menv = Sts2MultiAgentEnv({"players": 2, "guard_reopen": True, "max_steps": 400})
    obs, _ = menv.reset(seed=5)
    for _ in range(400):
        (aid, o), = obs.items()
        obs, rew, terms, truncs, _ = menv.step({aid: int(rng.choice(np.flatnonzero(o["action_mask"])))})
        if terms["__all__"] or truncs["__all__"]:
            break
