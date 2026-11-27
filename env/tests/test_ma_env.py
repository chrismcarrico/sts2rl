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
    from sts2rl import Sts2Env
    from sts2rl.ma_env import Sts2MultiAgentEnv

    for bad in ({"characters": "Ironclad"}, {"party": []}, {"ascension": 25}, {"ascension": -1}, {"ascension": (5, 2)}):
        with pytest.raises(ValueError):
            Sts2MultiAgentEnv({"players": 2, **bad} if "party" not in bad else bad)
    for bad in ({"characters": "Ironclad"}, {"characters": []}, {"ascension": 11}, {"ascension": (5, 2)}):
        with pytest.raises(ValueError):
            Sts2Env(bad)
    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"players": 2, "characters": []})
    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"players": 2, "characters": ["Ironclad", "Wizard"]})
    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"party": ["Ironclad", "Wizard"]})


def test_intent_damage_is_computed_for_the_observing_player():
    sim = Sts2Sim().reset(seed="INTENT", mode="combat", scenario={"encounter": "NibbitsWeak"}, characters=["Ironclad", "Silent"])
    before = [sum((i["damage"] or 0) * (i["hits"] or 0) for e in sim.observation(p)["enemies"] for i in e["intents"]) for p in (0, 1)]
    assert before[0] == before[1]
    assert sim.observation(0)["global"]["incoming_damage"] == before[0]


def _play_to(sim, want, guard=None, limit=4000, pick=None):
    """Steps player 0 (first legal action, or `pick`) until `want(observation)` holds."""
    for _ in range(limit):
        if sim.done:
            return False
        o = sim.observation(0)
        if want(o):
            return True
        legal = sim.legal_action_indices(0)
        if not legal:
            sim.step(sim.legal_actions(0)[0], 0)
            continue
        i = pick(sim, o, legal) if pick else legal[0]
        guard.step(sim, 0, i) if guard else sim.step_index(i, 0)
    return False


def _shop_pick(sim, o, legal):
    # Leave shops (the last option is leaving) so runs go on.
    ch = o["choice"]
    return legal[-1] if ch and ch["kind"] == "Shop" else legal[0]


def test_reopen_guard_masks_a_cancelled_opener_by_identity():
    from sts2rl.guard import ReopenGuard
    from sts2rl import Select, Skip

    def cheap_buy(o):
        """An item before the removal that leaves enough gold for the removal, if any."""
        ch = o["choice"]
        if not (ch and ch["kind"] == "Shop"):
            return None
        ops = ch["options"]
        rem = next((i for i, op in enumerate(ops) if op["kind"] == "ShopRemoval" and op["affordable"]), None)
        if rem is None:
            return None
        gold = o["global"]["gold"]
        return next((i for i, op in enumerate(ops[:rem]) if op["affordable"] and op["kind"] != "ShopPotion" and op["cost"] + ops[rem]["cost"] <= gold), None)

    def at_shop(o):
        return cheap_buy(o) is not None

    for seed in range(30):
        sim = Sts2Sim().reset(seed=f"SH{seed}", character="Ironclad")
        if not _play_to(sim, at_shop, pick=_shop_pick):
            continue
        guard = ReopenGuard()
        ch = sim.observation()["choice"]
        removal = next(i for i, op in enumerate(ch["options"]) if op["kind"] == "ShopRemoval")
        idx = sim.index_of_action(Select(removal))
        guard.step(sim, 0, idx)
        assert sim.observation()["choice"]["kind"] == "DeckForRemoval"
        guard.step(sim, 0, sim.index_of_action(Skip()))
        assert sim.observation()["choice"]["kind"] == "Shop"
        assert sim.action_mask()[idx] == 1 and guard.mask(sim, 0, sim.action_mask())[idx] == 0
        assert not guard.allowed(sim, 0, idx)
        # Buy something else: the removal moves up the list and stays masked.
        buy = cheap_buy(sim.observation())
        guard.step(sim, 0, sim.index_of_action(Select(buy)))
        while sim.observation()["choice"]["kind"] != "Shop":
            guard.step(sim, 0, sim.legal_action_indices(0)[0])
        ch = sim.observation()["choice"]
        removal = next(i for i, op in enumerate(ch["options"]) if op["kind"] == "ShopRemoval")
        idx = sim.index_of_action(Select(removal))
        assert sim.action_mask()[idx] == 1, "still affordable"
        # The purchase changed the player's state: the ban is dropped (the removal may be worth
        # reconsidering), and backing out again bans it again, wherever it now is.
        assert guard.mask(sim, 0, sim.action_mask())[idx] == 1
        guard.step(sim, 0, idx)
        guard.step(sim, 0, sim.index_of_action(Skip()))
        mask = guard.mask(sim, 0, sim.action_mask())
        assert mask[idx] == 0
        assert mask.sum() == sim.action_mask().sum() - 1, "nothing else is masked"
        return
    pytest.skip("no shop with an affordable removal and another item reached")


def test_reopen_guard_bans_a_skipped_card_reward_only():
    from sts2rl.guard import ReopenGuard
    from sts2rl import Select

    def at_rewards(o):
        ch = o["choice"]
        return bool(ch and ch["kind"] == "Rewards" and len(ch["options"]) >= 2 and any(op["kind"] == "CardPack" for op in ch["options"]))

    for seed in range(12):
        sim = Sts2Sim().reset(seed=f"CR{seed}", character="Silent")
        if not _play_to(sim, at_rewards, pick=_shop_pick):
            continue
        guard = ReopenGuard()
        ch = sim.observation()["choice"]
        pack = next(i for i, op in enumerate(ch["options"]) if op["kind"] == "CardPack")
        guard.step(sim, 0, sim.index_of_action(Select(pack)))
        inner = sim.observation()["choice"]
        skip = next(i for i, op in enumerate(inner["options"]) if op["kind"] == "CardRewardSkip")
        guard.step(sim, 0, sim.index_of_action(Select(skip)))
        ch = sim.observation()["choice"]
        assert ch["kind"] == "Rewards"
        pack = next(i for i, op in enumerate(ch["options"]) if op["kind"] == "CardPack")
        full = sim.action_mask()
        mask = guard.mask(sim, 0, full)
        assert mask[sim.index_of_action(Select(pack))] == 0
        assert mask.sum() == full.sum() - 1
        return
    pytest.skip("no reward screen with a card pack and another reward reached")


def test_reopen_guard_handles_a_cancelled_smith():
    from sts2rl.guard import ReopenGuard
    from sts2rl import Select, Skip

    def is_smith(op):
        rest = op.get("rest")
        return op["kind"] == "Rest" and ("Smith" in rest if isinstance(rest, (dict, str)) else False)

    for seed in range(20):
        sim = Sts2Sim().reset(seed=f"SM{seed}", character="Ironclad")
        if not _play_to(sim, lambda o: bool(o["choice"] and o["choice"]["kind"] == "RestSite" and any(is_smith(op) for op in o["choice"]["options"])), pick=_shop_pick, limit=6000):
            continue
        guard = ReopenGuard()
        ch = sim.observation()["choice"]
        smith = next(i for i, op in enumerate(ch["options"]) if is_smith(op))
        idx = sim.index_of_action(Select(smith))
        guard.step(sim, 0, idx)
        assert sim.observation()["choice"]["kind"] != "RestSite"
        guard.step(sim, 0, sim.index_of_action(Skip()))
        assert sim.observation()["choice"]["kind"] == "RestSite"
        assert guard.mask(sim, 0, sim.action_mask())[idx] == 0
        return
    pytest.skip("no rest site with Smith reached")


def test_reopen_guard_tells_identical_options_apart():
    from sts2rl.guard import _option_keys

    pack = {"kind": "CardPack", "card": None, "relic": None, "potion": None, "amount": 3, "rest": None, "key": None}
    smith = {"kind": "Rest", "card": None, "relic": None, "potion": None, "amount": 0, "rest": {"Smith": {"count": 1}}, "key": None}
    keys = _option_keys({"options": [pack, dict(pack), smith]})
    assert len(set(keys)) == 3, "two identical card packs are two options"
    hash(keys[2])  # a dict-valued field is hashable in a key


def test_reopen_guard_does_not_ban_an_opener_that_changed_something():
    from sts2rl.guard import ReopenGuard
    from sts2rl import Select

    # Taking a card reward (not skipping) changes the screen: nothing is banned.
    for seed in range(12):
        sim = Sts2Sim().reset(seed=f"CR{seed}", character="Silent")
        if not _play_to(sim, lambda o: bool(o["choice"] and o["choice"]["kind"] == "Rewards" and any(op["kind"] == "CardPack" for op in o["choice"]["options"])), pick=_shop_pick):
            continue
        guard = ReopenGuard()
        ch = sim.observation()["choice"]
        pack = next(i for i, op in enumerate(ch["options"]) if op["kind"] == "CardPack")
        guard.step(sim, 0, sim.index_of_action(Select(pack)))
        inner = sim.observation()["choice"]
        card = next(i for i, op in enumerate(inner["options"]) if op["kind"] == "Card")
        guard.step(sim, 0, sim.index_of_action(Select(card)))
        assert not guard._banned.get(0)
        return
    pytest.skip("no card reward reached")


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


def test_playable_is_false_when_the_player_cannot_play():
    from sts2rl import EndTurn

    sim = Sts2Sim().reset(seed="X1", mode="combat", scenario={"encounter": "NibbitsWeak"}, characters=["Ironclad", "Silent"])
    assert any(c["playable"] for c in sim.observation(0)["hand"])
    sim.step(EndTurn(), 0)
    assert sim.legal_actions(0) == []
    assert not any(c["playable"] for c in sim.observation(0)["hand"]), "player 0 has ended the turn"
    assert any(c["playable"] for c in sim.observation(1)["hand"])


def test_env_config_values_are_checked():
    from sts2rl import Sts2Env
    from sts2rl.ma_env import Sts2MultiAgentEnv

    for good in ({"ascension": np.int64(3)}, {"ascension": (np.int64(1), np.int64(3))}, {"ascension": [0, 10]}, {"guard_reopen": np.bool_(True)}):
        Sts2Env(good)
        Sts2MultiAgentEnv({"players": 2, **good})
    for bad in ({"ascension": True}, {"ascension": 2.0}, {"ascension": None}, {"ascension": (3,)}, {"ascension": (1, 2, 3)}, {"ascension": "3"},
                {"max_steps": 0}, {"guard_reopen": "no"}, {"auto_single_action": 1}, {"characters": {"Silent": 1}}):
        with pytest.raises(ValueError):
            Sts2Env(bad)
        with pytest.raises(ValueError):
            Sts2MultiAgentEnv({"players": 2, **bad})
    for bad in (2.5, True, 0):
        with pytest.raises(ValueError):
            Sts2MultiAgentEnv({"players": bad})


def test_unknown_config_keys_and_bad_callables_are_rejected():
    from sts2rl import Sts2Env
    from sts2rl.ma_env import Sts2MultiAgentEnv

    for bad in ({"ascention": 3}, {"reward_fn": "sparse"}, {"reward_fn": None}, {"scenario": "NibbitsWeak"}, {"scenario": 3}):
        with pytest.raises(ValueError):
            Sts2Env(bad)
        with pytest.raises(ValueError):
            Sts2MultiAgentEnv({"players": 2, **bad})
    with pytest.raises(ValueError):
        Sts2MultiAgentEnv({"players": 2, "schedul": "random"})
    Sts2Env({"mode": "combat", "scenario": lambda rng: {"encounter": "NibbitsWeak"}})
    Sts2MultiAgentEnv({"players": 2, "mode": "combat", "scenario": {"encounter": "NibbitsWeak"}, "schedule": "random"})


def _is_smith(op):
    rest = op.get("rest")
    return op["kind"] == "Rest" and ("Smith" in rest if isinstance(rest, (dict, str)) else False)


def test_guard_never_auto_takes_an_option_it_narrowed_the_screen_to():
    from sts2rl import Select, Skip, Sts2Env

    for seed in range(20):
        sim = Sts2Sim().reset(seed=f"SM{seed}", character="Ironclad")
        at_rest = lambda o: bool(o["choice"] and o["choice"]["kind"] == "RestSite" and len(o["choice"]["options"]) == 2 and any(_is_smith(op) for op in o["choice"]["options"]))
        if not _play_to(sim, at_rest, pick=_shop_pick, limit=6000):
            continue
        env = Sts2Env({"guard_reopen": True})
        env.sim = sim
        env.guard.reset()
        smith = next(i for i, op in enumerate(sim.observation()["choice"]["options"]) if _is_smith(op))
        env._take(sim.index_of_action(Select(smith)))
        env._take(sim.index_of_action(Skip()))
        env._advance()
        assert sim.observation()["choice"]["kind"] == "RestSite", "Heal is left to the agent"
        assert env._observe()["action_mask"].sum() == 1, "Smith is masked"
        return
    pytest.skip("no Heal/Smith rest site reached")


def test_guard_builds_no_observation_outside_room_screens():
    from sts2rl.guard import ReopenGuard

    sim = Sts2Sim().reset(seed="GP", mode="combat", scenario={"encounter": "NibbitsWeak"})
    guard = ReopenGuard()
    calls = []
    real = sim.observation
    sim.observation = lambda *a, **k: calls.append(1) or real(*a, **k)
    for _ in range(30):
        if sim.done or not sim.legal_action_indices(0):
            break
        guard.step(sim, 0, sim.legal_action_indices(0)[0])
    assert not calls, "combat steps build no observation"
