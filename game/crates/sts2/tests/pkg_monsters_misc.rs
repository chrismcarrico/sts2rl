//! Package `monsters-misc`: event / test monsters, their encounters and `BattlewornDummyTimeLimitPower`.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::monster::{self, Intent};
use sts2::core::prelude::{CreatureCmd, Dec, OstyCmd};
use sts2::core::registry::{encounter_b, monster_b};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DEF: CardId = CardId::DefendIronclad;

// ------------------------------------------------------------------ helpers

/// An Ironclad with five Defends and 9999 HP (so that long move sequences can be observed).
fn tank(seed: &str, asc: u8) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, CharacterId::Ironclad);
    spec.deck = Some(vec![(DEF, 0); 5]);
    spec.relics = Some(vec![]);
    spec.ascension = asc;
    spec.max_hp = Some(9999);
    Sim::sandbox(&spec)
}

fn solo(m: MonsterId, asc: u8) -> Sim {
    let mut s = tank("MM", asc);
    fight(&mut s, &[m]);
    s
}

fn encounter(seed: &str, e: EncounterId, asc: u8) -> Sim {
    let mut s = tank(seed, asc);
    s.start_combat(SandboxCombat::Encounter(e));
    s
}

/// Ends `n` turns; for each, the move enemy `i` was about to perform and the HP the player lost.
fn observe(sim: &mut Sim, i: usize, n: usize) -> Vec<(&'static str, i32)> {
    let mut out = Vec::new();
    for _ in 0..n {
        let en = enemy(sim, i);
        let mv = next_move(sim, en);
        let before = player_hp(sim);
        sim.step(Action::EndTurn);
        out.push((mv, before - player_hp(sim)));
    }
    out
}

fn monster_ids(sim: &Sim) -> Vec<MonsterId> {
    sim.g.combat().enemies.iter().map(|c| sim.g.monster(*c).id).collect()
}

fn slot(sim: &Sim, i: usize) -> Option<&'static str> {
    let c = sim.g.creature(enemy(sim, i));
    let enc = sim.g.combat().encounter?;
    if c.slot < 0 {
        None
    } else {
        Some(enc.def().slots[c.slot as usize])
    }
}

// ------------------------------------------------------------------ The Adversary

#[test]
fn the_adversary_mk_one_cycles_smash_beam_barrage() {
    for asc in [0, 10] {
        let mut s = solo(MonsterId::TheAdversaryMkOne, asc);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), 100);
        assert!(!s.g.has_power(en, PowerId::ArtifactPower), "Artifact is applied with amount 0");
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("SMASH_MOVE", 12), ("BEAM_MOVE", 15), ("BARRAGE_MOVE", 16), ("SMASH_MOVE", 14), ("BEAM_MOVE", 17), ("BARRAGE_MOVE", 20)]
        );
        assert_eq!(power(&s, en, PowerId::StrengthPower), 4);
    }
}

#[test]
fn the_adversary_mk_two_cycles_bash_flame_beam_barrage() {
    for asc in [0, 10] {
        let mut s = solo(MonsterId::TheAdversaryMkTwo, asc);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), 200);
        assert_eq!(power(&s, en, PowerId::ArtifactPower), 1);
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("BASH_MOVE", 13), ("FLAME_BEAM_MOVE", 16), ("BARRAGE_MOVE", 18), ("BASH_MOVE", 16), ("FLAME_BEAM_MOVE", 19), ("BARRAGE_MOVE", 24)]
        );
        assert_eq!(power(&s, en, PowerId::StrengthPower), 6);
    }
}

#[test]
fn the_adversary_mk_three_cycles_crash_flame_beam_barrage() {
    for asc in [0, 10] {
        let mut s = solo(MonsterId::TheAdversaryMkThree, asc);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), 300);
        assert_eq!(power(&s, en, PowerId::ArtifactPower), 2);
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("CRASH_MOVE", 15), ("FLAME_BEAM_MOVE", 18), ("BARRAGE_MOVE", 20), ("CRASH_MOVE", 19), ("FLAME_BEAM_MOVE", 22), ("BARRAGE_MOVE", 28)]
        );
        assert_eq!(power(&s, en, PowerId::StrengthPower), 8);
    }
}

// ------------------------------------------------------------------ Fake Merchant

fn fake_merchant(seed: &str, asc: u8) {
    let (swipe, throw, max_hp) = if asc >= 9 { (15, 10, 175) } else { (13, 9, 165) };
    let mut s = encounter(seed, EncounterId::FakeMerchantEventEncounter, asc);
    let en = enemy(&s, 0);
    assert_eq!(monster_ids(&s), vec![MonsterId::FakeMerchantMonster]);
    assert_eq!(slot(&s, 0), Some("merchant"));
    assert_eq!(hp(&s, en), max_hp);
    let mut moves: Vec<&'static str> = Vec::new();
    for turn in 0..24 {
        let mv = next_move(&s, en);
        let strength = power(&s, en, PowerId::StrengthPower);
        let frail = power(&s, P, PowerId::FrailPower);
        let before = player_hp(&s);
        s.step(Action::EndTurn);
        let lost = before - player_hp(&s);
        match mv {
            "SWIPE_MOVE" => assert_eq!(lost, swipe + strength),
            "SPEW_COINS_MOVE" => assert_eq!(lost, 8 * (2 + strength)),
            "THROW_RELIC_MOVE" => {
                assert_eq!(lost, throw + strength);
                assert!(s.g.has_power(P, PowerId::FrailPower), "Frail 1 (was {frail})");
            }
            "ENRAGE_MOVE" => {
                assert_eq!(lost, 0);
                assert_eq!(power(&s, en, PowerId::StrengthPower), strength + 2);
            }
            other => panic!("unexpected move {other}"),
        }
        if turn == 0 {
            assert_eq!(mv, "SWIPE_MOVE", "the initial state");
        }
        if let Some(prev) = moves.last() {
            assert_ne!(*prev, mv, "every branch is CannotRepeat");
            if *prev == "THROW_RELIC_MOVE" {
                assert_ne!(mv, "ENRAGE_MOVE", "RAND_ATTACK_MOVE has no Enrage");
            }
        }
        if mv == "ENRAGE_MOVE" {
            assert!(!moves.iter().rev().take(3).any(|m| *m == "ENRAGE_MOVE"), "Enrage has a cooldown of 3 moves: {moves:?}");
        }
        moves.push(mv);
    }
    for m in ["SWIPE_MOVE", "SPEW_COINS_MOVE", "THROW_RELIC_MOVE", "ENRAGE_MOVE"] {
        assert!(moves.contains(&m), "{m} never chosen in {moves:?}");
    }
}

#[test]
fn fake_merchant_moves_and_damage() {
    for seed in ["FM1", "FM2", "FM3"] {
        fake_merchant(seed, 0);
        fake_merchant(seed, 10);
    }
}

#[test]
fn fake_merchant_intents() {
    let s = solo(MonsterId::FakeMerchantMonster, 0);
    let en = enemy(&s, 0);
    let intents = monster::intents(&s.g, en);
    assert!(matches!(intents[..], [Intent::SingleAttack(a)] if a.get(&s.g, en) == 13));
    let s = solo(MonsterId::FakeMerchantMonster, 10);
    let en = enemy(&s, 0);
    let intents = monster::intents(&s.g, en);
    assert!(matches!(intents[..], [Intent::SingleAttack(a)] if a.get(&s.g, en) == 15));
    // MinGoldReward/MaxGoldReward are overridden to 300 (no Poverty scaling).
    assert_eq!(encounter_b(EncounterId::FakeMerchantEventEncounter).gold_reward_range(&s.g), Some((300, 300)));
}

// ------------------------------------------------------------------ test monsters

#[test]
fn multi_attack_move_monster_pokes_five_times() {
    for asc in [0, 10] {
        let mut s = solo(MonsterId::MultiAttackMoveMonster, asc);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), 999);
        assert!(matches!(monster::intents(&s.g, en)[..], [Intent::MultiAttack(d, n)] if d.get(&s.g, en) == 1 && n.get(&s.g, en) == 5));
        assert_eq!(observe(&mut s, 0, 6), vec![("POKE", 5); 6]);
    }
}

#[test]
fn architect_does_nothing() {
    for asc in [0, 10] {
        let mut s = encounter("MM", EncounterId::TheArchitectEventEncounter, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::Architect]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), 9999);
        assert!(matches!(monster::intents(&s.g, en)[..], [Intent::Hidden]));
        assert_eq!(observe(&mut s, 0, 6), vec![("NOTHING", 0); 6]);
    }
}

#[test]
fn pet_monsters_do_nothing() {
    for id in [MonsterId::Byrdpip, MonsterId::PaelsLegion] {
        for asc in [0, 10] {
            let mut s = solo(MonsterId::SingleAttackMoveMonster, asc);
            let pet = s.with_cx(|cx| OstyCmd::add_pet(cx, PlayerId::P0, id));
            assert_eq!(hp(&s, pet), 9999);
            assert!(s.g.combat().allies.contains(&pet));
            assert!(monster_b(id).ported());
            let graph = monster::graph_of(&s.g, pet);
            assert_eq!(graph.id(graph.initial), "NOTHING_MOVE");
            // The enemy's attack hits the player, not the pet.
            assert_eq!(observe(&mut s, 0, 6), vec![("POKE", 1); 6]);
            assert_eq!(hp(&s, pet), 9999);
        }
    }
}

// ------------------------------------------------------------------ Battleworn Dummy

#[test]
fn battle_friends_leave_after_three_turns() {
    for (id, max_hp) in [(MonsterId::BattleFriendV1, 75), (MonsterId::BattleFriendV2, 150), (MonsterId::BattleFriendV3, 300)] {
        for asc in [0, 10] {
            let mut s = solo(id, asc);
            let en = enemy(&s, 0);
            assert_eq!(hp(&s, en), max_hp);
            assert_eq!(power(&s, en, PowerId::BattlewornDummyTimeLimitPower), 3);
            assert!(monster::intents(&s.g, en).is_empty());
            assert_eq!(observe(&mut s, 0, 2), vec![("NOTHING_MOVE", 0); 2]);
            assert_eq!(power(&s, en, PowerId::BattlewornDummyTimeLimitPower), 1);
            assert!(s.in_combat());
            s.step(Action::EndTurn);
            assert_eq!(s.g.combat().escaped, vec![en]);
            assert_eq!(s.context(), Context::CombatOver { victory: true });
            assert_eq!(s.g.combat().encounter_state[1], 0, "RanOutOfTime is only recorded in the dummy's own encounter");
        }
    }
}

#[test]
fn battleworn_dummy_time_limit_records_running_out_of_time() {
    let mut s = solo(MonsterId::BattleFriendV1, 0);
    // The encounter itself cannot be started yet (see below), so tag the sandbox combat by hand.
    s.g.combat_mut().encounter = Some(EncounterId::BattlewornDummyEventEncounter);
    let en = enemy(&s, 0);
    end_turns(&mut s, 3);
    assert_eq!(s.g.combat().escaped, vec![en]);
    assert_eq!(s.g.combat().encounter_state[1], 1, "RanOutOfTime");
}

#[test]
fn battleworn_dummy_killed_in_time_does_not_run_out() {
    let mut s = solo(MonsterId::BattleFriendV1, 0);
    s.g.combat_mut().encounter = Some(EncounterId::BattlewornDummyEventEncounter);
    let en = enemy(&s, 0);
    end_turns(&mut s, 2);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, en, Dec::from_i32(75), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert!(s.g.is_dead(en));
    assert_eq!(s.g.combat().encounter_state[1], 0);
    assert!(!encounter_b(EncounterId::BattlewornDummyEventEncounter).should_give_rewards());
}

#[test]
#[should_panic(expected = "Setting must be set!")]
fn battleworn_dummy_encounter_needs_its_setting() {
    // Started without the event setting `Setting`: the C# `InvalidOperationException("Setting must be set!")`.
    sts2::init();
    encounter("MM", EncounterId::BattlewornDummyEventEncounter, 0);
}

// ------------------------------------------------------------------ Mysterious Knight

#[test]
fn mysterious_knight_is_a_buffed_flail_knight() {
    for (asc, max_hp) in [(0, 101), (10, 108)] {
        let mut s = encounter("MM", EncounterId::MysteriousKnightEventEncounter, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::MysteriousKnight]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::StrengthPower), 6);
        assert_eq!(power(&s, en, PowerId::PlatingPower), 6);
        assert_eq!(block(&s, en), 6, "Plating blocks before the first player turn");
        // The moves are FlailKnight's (another package): same graph object.
        let knight = s.with_cx(|cx| CreatureCmd::add(cx, MonsterId::FlailKnight, None));
        assert!(std::ptr::eq(monster::graph_of(&s.g, en), monster::graph_of(&s.g, knight)));
        // Plating: block again at the end of each enemy turn; it decays from round 2 on.
        end_turns(&mut s, 1);
        assert_eq!(power(&s, en, PowerId::PlatingPower), 6);
        assert_eq!(block(&s, en), 6);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, en, PowerId::PlatingPower), 5);
        assert_eq!(block(&s, en), 5);
        end_turns(&mut s, 4);
        assert_eq!(power(&s, en, PowerId::PlatingPower), 1);
    }
}

// ------------------------------------------------------------------ encounters

#[test]
fn punch_off_spawns_two_weakened_punch_constructs() {
    for seed in ["PO1", "PO2", "PO3", "PO4"] {
        let s = encounter(seed, EncounterId::PunchOffEventEncounter, 0);
        assert_eq!(monster_ids(&s), vec![MonsterId::PunchConstruct, MonsterId::PunchConstruct]);
        // The encounter's own Rng: seed + floor + hash(id); two `NextInt(2, 10)` draws in order.
        let slug = EncounterId::PunchOffEventEncounter.slug();
        let rng_seed = (s.g.seed as i32).wrapping_add(s.g.total_floor).wrapping_add(sts2::core::dotnet::hash::deterministic_hash_code(slug)) as u32;
        let mut rng = sts2::core::dotnet::Rng::new(rng_seed);
        let (a, b) = (rng.next_int_range(2, 10), rng.next_int_range(2, 10));
        let (first, second) = (s.g.monster(enemy(&s, 0)), s.g.monster(enemy(&s, 1)));
        assert_eq!(first.state[0], 1, "StartsWithFastPunch");
        assert_eq!(first.state[1], a, "StartingHpReduction");
        assert_eq!(second.state[0], 0);
        assert_eq!(second.state[1], b);
        assert!((2..10).contains(&a) && (2..10).contains(&b));
    }
}

#[test]
fn tunneler_normal_spawns_a_screaming_chomper_and_a_tunneler() {
    let s = encounter("MM", EncounterId::TunnelerNormal, 0);
    assert_eq!(monster_ids(&s), vec![MonsterId::Chomper, MonsterId::Tunneler]);
    assert_eq!(s.g.monster(enemy(&s, 0)).state[0], 1, "ScreamFirst");
    assert_eq!(s.g.monster(enemy(&s, 1)).state[0], 0);
    assert_eq!(EncounterId::TunnelerNormal.def().tags, &[EncounterTag::Burrower, EncounterTag::Chomper]);
}

#[test]
fn dense_vegetation_spawns_four_awake_wrigglers() {
    for (asc, bite) in [(0, 6), (10, 7)] {
        let mut s = encounter("MM", EncounterId::DenseVegetationEventEncounter, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::Wriggler; 4]);
        for i in 0..4 {
            assert_eq!(slot(&s, i), Some(["wriggler1", "wriggler2", "wriggler3", "wriggler4"][i]));
            assert_eq!(s.g.monster(enemy(&s, i)).state[0], 0, "StartStunned = false");
        }
        // Wrigglers 1 and 3 bite first, 2 and 4 wriggle first (+2 Strength); then they alternate.
        let moves: Vec<&str> = (0..4).map(|i| next_move(&s, enemy(&s, i))).collect();
        assert_eq!(moves, vec!["NASTY_BITE_MOVE", "WRIGGLE_MOVE", "NASTY_BITE_MOVE", "WRIGGLE_MOVE"]);
        let lost: Vec<i32> = observe(&mut s, 0, 6).into_iter().map(|(_, d)| d).collect();
        // Bites alone; the status cards the wriggles shuffle in add their own end-of-turn damage on top.
        let bites = [2 * bite, 2 * (bite + 2), 2 * (bite + 2), 2 * (bite + 4), 2 * (bite + 4), 2 * (bite + 6)];
        assert_eq!(lost[0], bites[0]);
        for (l, b) in lost.iter().zip(bites) {
            assert!(*l >= b, "lost {lost:?}, bites {bites:?}");
        }
    }
}
