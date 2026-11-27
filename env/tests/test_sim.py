import copy
import pickle
import random
from pathlib import Path

import pytest

import sts2rl
from sts2rl import CHARACTERS, EndTurn, PlayCard, Select, Sts2Sim

REFERENCE = Path(__file__).resolve().parents[2] / "game/crates/sts2-agent/tests/data/reference_hash.txt"


def play(sim: Sts2Sim, seed: int, max_steps: int = 50_000) -> int:
    rng = random.Random(seed)
    n = 0
    while not sim.done and n < max_steps:
        sim.step(rng.choice(sim.legal_actions()))
        n += 1
    return n


@pytest.mark.parametrize("character", CHARACTERS)
def test_random_agent_finishes_a_run(character):
    sim = Sts2Sim().reset(f"PY{character}", character)
    assert sim.context == "Choice" and sim.victory is None
    assert play(sim, 1) > 10
    assert sim.done and sim.context == "RunOver" and sim.victory in (True, False)
    assert sim.legal_actions() == []


def test_same_state_as_the_rust_api():
    """The script of `sts2-agent`'s `reference_hash` test, through the binding."""
    sim = Sts2Sim().reset("REFERENCE", "Ironclad")
    for _ in range(300):
        legal = sim.legal_actions()
        if not legal:
            break
        sim.step(legal[0])
    assert sim.state_hash() == int(REFERENCE.read_text())


def test_same_seed_and_actions_give_the_same_game():
    a, b = Sts2Sim().reset("DET", "Defect", 3), Sts2Sim().reset("DET", "Defect", 3)
    rng = random.Random(7)
    for _ in range(400):
        if a.done:
            break
        action = rng.choice(a.legal_actions())
        a.step(action)
        b.step(action)
        assert a.state_hash() == b.state_hash()
    assert Sts2Sim().reset("OTHER", "Defect", 3).state_hash() != Sts2Sim().reset("DET", "Defect", 3).state_hash()


def test_copies_continue_identically(tmp_path):
    sim = Sts2Sim().reset("COPY", "Necrobinder")
    play(sim, 3, max_steps=40)
    sim.save(tmp_path / "game.sts2")
    copies = [sim.clone(), Sts2Sim.from_bytes(sim.to_bytes()), pickle.loads(pickle.dumps(sim)), copy.deepcopy(sim), Sts2Sim.load(tmp_path / "game.sts2")]
    assert all(c.state_hash() == sim.state_hash() for c in copies)
    rng = random.Random(5)
    for _ in range(60):
        if sim.done:
            break
        action = rng.choice(sim.legal_actions())
        for s in [sim, *copies]:
            s.step(action)
    assert all(c.state_hash() == sim.state_hash() for c in copies)
    # A clone is independent of its source.
    other = sim.clone()
    if not other.done:
        other.step(other.legal_actions()[0])
        assert other.state_hash() != sim.state_hash()


def test_illegal_action_is_rejected():
    sim = Sts2Sim().reset("ILLEGAL", "Ironclad")
    with pytest.raises(ValueError):
        sim.step(EndTurn())
    with pytest.raises(ValueError):
        sim.step(Select(99))


def test_combat_mode_and_observation():
    sim = Sts2Sim().reset("FIGHT", mode="combat", scenario={"character": "Ironclad", "encounter": "NibbitsWeak", "deck": ["StrikeIronclad"] * 5 + [("DefendIronclad", 1)] * 5, "relics": [], "hp": 40})
    assert sim.context == "CombatPlay"
    obs = sim.observation()
    assert obs["global"]["hp"] == 40 and obs["global"]["in_combat"] and obs["global"]["encounter"] == "NibbitsWeak"
    assert len(obs["hand"]) == 5 and len(obs["cards"]) == 5 and obs["relics"] == []
    assert {c["id"] for c in obs["hand"] + obs["cards"]} == {"StrikeIronclad", "DefendIronclad"}
    assert all(c["upgrade"] == 1 for c in obs["hand"] + obs["cards"] if c["id"] == "DefendIronclad")
    enemy = obs["enemies"][0]
    assert enemy["alive"] and enemy["hp"] > 0 and enemy["intents"]
    # A targeted card names the enemy by its creature number.
    strikes = [a for a in sim.legal_actions() if isinstance(a, PlayCard) and a.target is not None]
    assert strikes and all(a.target in [e["creature"] for e in obs["enemies"]] for a in strikes)
    play(sim, 2)
    assert sim.done and sim.context in ("CombatOver", "GameOver") and sim.victory in (True, False)


def test_monsters_in_an_encounters_slots():
    sim = Sts2Sim().reset("SLOTS", mode="combat", scenario={"monsters": ["Myte", "Myte"], "layout": "MytesNormal"})
    assert [e["monster"] for e in sim.observation()["enemies"]] == ["Myte", "Myte"]


def test_numbered_actions_match_typed_actions():
    sim = Sts2Sim().reset("NUMBERED", "Regent")
    rng = random.Random(11)
    n_actions = sts2rl.layout()["actions"]["n"]
    for _ in range(300):
        if sim.done:
            break
        legal = sim.legal_actions()
        indices = sim.legal_action_indices()
        mask = sim.action_mask()
        assert mask.shape == (n_actions,) and sorted(indices) == list(mask.nonzero()[0])
        for action in legal:
            i = sim.index_of_action(action)
            if i is not None:
                assert sim.action_of_index(i) == action
        sim.step_index(rng.choice(indices))


def test_events_are_recorded_when_asked():
    sim = Sts2Sim().reset("EVENTS", mode="combat", scenario={"encounter": "NibbitsWeak"})
    assert sim.events() == []
    sim.log_enabled = True
    sim.step(next(a for a in sim.legal_actions() if isinstance(a, PlayCard)))
    events = sim.events()
    assert any("CardPlayed" in e for e in events if isinstance(e, dict))
    assert sim.events() == []


def test_names_and_layout():
    assert "StrikeIronclad" in sts2rl.names("card") and "Ironclad" in sts2rl.names("character")
    lay = sts2rl.layout()
    assert [g["name"] for g in lay["groups"]][:3] == ["global", "hand", "cards"]
    first = 0
    for _, start, size in lay["actions"]["segments"]:
        assert start == first
        first += size
    assert first == lay["actions"]["n"]


def test_run_setup_is_not_in_the_first_event_log():
    sim = Sts2Sim().reset(seed="LOGT", character="Ironclad")
    sim.step(sim.legal_actions()[0])
    sim.log_enabled = True
    sim.step(sim.legal_actions()[0])
    assert not any("Healed" in e and e["Healed"]["amount"] == 80 for e in sim.events() if isinstance(e, dict))


def test_unaffordable_shop_entries_are_not_legal():
    from sts2rl import Select

    for seed in ("SH1", "SH2", "SH3", "SH4", "SH5", "SH6"):
        sim = Sts2Sim().reset(seed=seed, character="Ironclad")
        for _ in range(3000):
            if sim.done:
                break
            o = sim.observation()
            if o["choice"] and o["choice"]["kind"] == "Shop":
                for a in sim.legal_actions():
                    if isinstance(a, Select):
                        assert o["choice"]["options"][a.idx]["affordable"]
            legal = sim.legal_actions()
            sim.step(legal[-1] if o["choice"] and o["choice"]["kind"] == "Shop" else legal[0])


def test_event_only_encounters_are_refused_in_combat_mode():
    with pytest.raises(ValueError):
        Sts2Sim().reset(mode="combat", scenario={"character": "Regent", "encounter": "BattlewornDummyEventEncounter"})


def test_observed_max_energy_and_orb_values_are_the_real_ones():
    sim = Sts2Sim().reset(mode="combat", seed="S", scenario={"character": "Ironclad", "deck": [("StrikeIronclad", 0)] * 5, "relics": ["Sozu"], "monsters": ["BigDummy"]})
    g = sim.observation()["global"]
    assert g["energy"] == g["max_energy"] == 4
    sim = Sts2Sim().reset(mode="combat", seed="S", scenario={"character": "Defect", "deck": [("Zap", 0)] * 5, "monsters": ["BigDummy"]})
    orbs = sim.observation()["orbs"]
    assert orbs and orbs[0]["id"] == "LightningOrb" and orbs[0]["passive"] == 3 and orbs[0]["evoke"] == 8


def test_playable_matches_the_legal_actions():
    from sts2rl import PlayCard

    for seed in range(40):
        sim = Sts2Sim().reset(seed=f"PLAY{seed}", mode="combat", scenario={"character": "Silent", "encounter": "TestSubjectBoss", "hp": 9999, "max_hp": 9999})
        rng = random.Random(seed)
        for _ in range(300):
            if sim.done:
                break
            if sim.context in ("CombatPlay", "Choice"):  # choices included: nothing is playable then
                hand = sim.observation()["hand"]
                playable = {i for i, c in enumerate(hand) if c["playable"]}
                legal = {a.hand for a in sim.legal_actions() if isinstance(a, PlayCard)}
                assert playable == legal, (seed, playable, legal)
            sim.step(rng.choice(sim.legal_actions()))
