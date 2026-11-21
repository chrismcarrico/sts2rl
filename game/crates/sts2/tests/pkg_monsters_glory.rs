//! Package `monsters-glory`: monsters, encounters and monster powers of the Glory act.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::dotnet::Rng;
use sts2::core::monster::{self, Intent};
use sts2::core::prelude::{combat, CreatureCmd, Dec};
use sts2::core::registry::power_b;
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

/// An Ironclad with 9999 HP (so that long move sequences can be observed).
fn tank_with(seed: &str, asc: u8, deck: &[(CardId, u8)]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, CharacterId::Ironclad);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(vec![]);
    spec.ascension = asc;
    spec.max_hp = Some(9999);
    Sim::sandbox(&spec)
}

/// A 40-card deck: no reshuffle within the observed turns, so generated status cards stay where they were put.
fn tank(seed: &str, asc: u8) -> Sim {
    tank_with(seed, asc, &[(DEF, 0); 40])
}

fn solo_seed(seed: &str, m: MonsterId, asc: u8) -> Sim {
    let mut s = tank(seed, asc);
    fight(&mut s, &[m]);
    s
}

fn solo(m: MonsterId, asc: u8) -> Sim {
    solo_seed("GL", m, asc)
}

fn encounter(seed: &str, e: EncounterId, asc: u8) -> Sim {
    let mut s = tank(seed, asc);
    s.start_combat(SandboxCombat::Encounter(e));
    s
}

fn history_len(sim: &Sim) -> usize {
    sim.g.combat().history.entries.len()
}

/// Unblocked damage `dealer` dealt to the player since history index `from`.
fn dealt_since(sim: &Sim, from: usize, dealer: CreatureId) -> i32 {
    sim.g.combat().history.entries[from..]
        .iter()
        .map(|e| match &e.kind {
            HistoryKind::DamageReceived { result, dealer: d, .. } if *d == Some(dealer) && result.receiver == P => result.unblocked_damage,
            _ => 0,
        })
        .sum()
}

/// Ends one turn; for every enemy present before it: its creature, the move it intended and the damage it dealt.
fn turn(sim: &mut Sim) -> Vec<(CreatureId, &'static str, i32)> {
    let enemies: Vec<CreatureId> = sim.g.combat().enemies.clone();
    let intended: Vec<&'static str> = enemies.iter().map(|c| next_move(sim, *c)).collect();
    let from = history_len(sim);
    sim.step(Action::EndTurn);
    enemies.iter().zip(intended).map(|(c, mv)| (*c, mv, dealt_since(sim, from, *c))).collect()
}

/// Ends `n` turns; for each, the move enemy `i` was about to perform and the damage it dealt to the player.
fn observe(sim: &mut Sim, i: usize, n: usize) -> Vec<(&'static str, i32)> {
    let mut out = Vec::new();
    for _ in 0..n {
        let r = turn(sim);
        out.push((r[i].1, r[i].2));
    }
    out
}

fn monster_ids(sim: &Sim) -> Vec<MonsterId> {
    sim.g.combat().enemies.iter().map(|c| sim.g.monster(*c).id).collect()
}

fn moves(sim: &Sim) -> Vec<&'static str> {
    sim.g.combat().enemies.iter().map(|c| next_move(sim, *c)).collect()
}

fn slot(sim: &Sim, c: CreatureId) -> Option<&'static str> {
    let cr = sim.g.creature(c);
    let enc = sim.g.combat().encounter?;
    if cr.slot < 0 {
        None
    } else {
        Some(enc.def().slots[cr.slot as usize])
    }
}

fn count(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

/// All cards of `id` in the player's combat piles.
fn count_all(sim: &Sim, id: CardId) -> usize {
    [PileType::Hand, PileType::Draw, PileType::Discard, PileType::Exhaust].iter().map(|p| count(sim, *p, id)).sum()
}

/// A powered attack by the player for `n`, followed by the win check a card play would run.
fn hit(sim: &mut Sim, target: CreatureId, n: i32) {
    sim.with_cx(|cx| {
        CreatureCmd::damage_one(cx, target, Dec::from_i32(n), ValueProp::MOVE, Some(P), None)?;
        combat::check_win_condition(cx).map(|_| ())
    });
}

fn strength(sim: &Sim, c: CreatureId) -> i32 {
    power(sim, c, PowerId::StrengthPower)
}

/// The encounter's own Rng: `seed + TotalFloor + hash(id)`.
fn encounter_rng(sim: &Sim, e: EncounterId) -> Rng {
    let h = sts2::core::dotnet::hash::deterministic_hash_code(e.slug());
    Rng::new((sim.g.seed as i32).wrapping_add(sim.g.total_floor).wrapping_add(h) as u32)
}

fn single_attack(sim: &Sim, c: CreatureId) -> Option<i32> {
    monster::intents(&sim.g, c).iter().find_map(|i| match i {
        Intent::SingleAttack(a) => Some(a.get(&sim.g, c)),
        _ => None,
    })
}

fn multi_attack(sim: &Sim, c: CreatureId) -> Option<(i32, i32)> {
    monster::intents(&sim.g, c).iter().find_map(|i| match i {
        Intent::MultiAttack(a, n) => Some((a.get(&sim.g, c), n.get(&sim.g, c))),
        _ => None,
    })
}

fn status_intent(sim: &Sim, c: CreatureId) -> Option<i32> {
    monster::intents(&sim.g, c).iter().find_map(|i| match i {
        Intent::Status(n) => Some(n.get(&sim.g, c)),
        _ => None,
    })
}

fn set_energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().pcs[0].energy = n;
        Ok(())
    });
}

// ------------------------------------------------------------------ weak encounters

#[test]
fn devoted_sculptor_incants_then_savages_with_ritual() {
    for (asc, savage, max_hp) in [(0, 12, 162), (10, 15, 172)] {
        let mut s = encounter("GL", EncounterId::DevotedSculptorWeak, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::DevotedSculptor]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(observe(&mut s, 0, 1), vec![("FORBIDDEN_INCANTATION_MOVE", 0)]);
        assert_eq!(power(&s, en, PowerId::RitualPower), 9);
        assert_eq!(single_attack(&s, en), Some(savage));
        // Ritual skips the turn it was applied, then gives 9 Strength at the end of each enemy turn.
        assert_eq!(
            observe(&mut s, 0, 5),
            vec![("SAVAGE_MOVE", savage), ("SAVAGE_MOVE", savage + 9), ("SAVAGE_MOVE", savage + 18), ("SAVAGE_MOVE", savage + 27), ("SAVAGE_MOVE", savage + 36)]
        );
        assert_eq!(strength(&s, en), 45);
    }
}

#[test]
fn turret_operator_unloads_twice_then_reloads() {
    for (asc, fire, max_hp) in [(0, 3, 41), (10, 4, 51)] {
        let mut s = solo(MonsterId::TurretOperator, asc);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(multi_attack(&s, en), Some((fire, 5)));
        assert_eq!(
            observe(&mut s, 0, 7),
            vec![
                ("UNLOAD_MOVE", 5 * fire),
                ("UNLOAD_MOVE_2", 5 * fire),
                ("RELOAD_MOVE", 0),
                ("UNLOAD_MOVE", 5 * (fire + 1)),
                ("UNLOAD_MOVE_2", 5 * (fire + 1)),
                ("RELOAD_MOVE", 0),
                ("UNLOAD_MOVE", 5 * (fire + 2))
            ]
        );
        assert_eq!(strength(&s, en), 2);
    }
}

#[test]
fn living_shield_slams_while_it_has_allies_then_smashes() {
    for (asc, smash, shield_hp, turret_hp) in [(0, 16, 55, 41), (10, 18, 65, 51)] {
        let mut s = encounter("GL", EncounterId::TurretOperatorWeak, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::LivingShield, MonsterId::TurretOperator]);
        let (shield, turret) = (enemy(&s, 0), enemy(&s, 1));
        assert_eq!(hp(&s, shield), shield_hp);
        assert_eq!(hp(&s, turret), turret_hp);
        assert_eq!(power(&s, shield, PowerId::RampartPower), 25);
        // Rampart: 25 block for every Turret Operator at the start of each player turn.
        assert_eq!(block(&s, turret), 25);
        assert_eq!(block(&s, shield), 0);
        for _ in 0..3 {
            assert_eq!(observe(&mut s, 0, 1), vec![("SHIELD_SLAM_MOVE", 6)]);
            assert_eq!(block(&s, turret), 25, "block does not pile up: it is cleared at the enemy turn start");
        }
        // Unpowered block: Frail on the turret would not matter; the amount is the power's amount.
        hit(&mut s, turret, 10);
        assert_eq!(block(&s, turret), 15);
        hit(&mut s, turret, 999);
        assert_eq!(monster_ids(&s), vec![MonsterId::LivingShield]);
        // The move was rolled while the turret lived; the branch is taken on the next roll.
        assert_eq!(observe(&mut s, 0, 1), vec![("SHIELD_SLAM_MOVE", 6)]);
        assert_eq!(observe(&mut s, 0, 4), vec![("SMASH_MOVE", smash), ("SMASH_MOVE", smash + 3), ("SMASH_MOVE", smash + 6), ("SMASH_MOVE", smash + 9)]);
        assert_eq!(strength(&s, shield), 12);
    }
}

#[test]
fn living_shield_alone_smashes_after_its_first_slam() {
    for (asc, smash) in [(0, 16), (10, 18)] {
        let mut s = solo(MonsterId::LivingShield, asc);
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("SHIELD_SLAM_MOVE", 6), ("SMASH_MOVE", smash), ("SMASH_MOVE", smash + 3), ("SMASH_MOVE", smash + 6), ("SMASH_MOVE", smash + 9), ("SMASH_MOVE", smash + 12)]
        );
    }
}

#[test]
fn rampart_does_nothing_without_a_turret_operator() {
    let mut s = tank("GL", 0);
    fight(&mut s, &[MonsterId::LivingShield, MonsterId::BigDummy]);
    end_turns(&mut s, 2);
    assert_eq!(block(&s, enemy(&s, 0)), 0);
    assert_eq!(block(&s, enemy(&s, 1)), 0);
}

// ------------------------------------------------------------------ scrolls of biting

/// Checks one Scroll of Biting over `n` turns: damage per move and the branch rules.
fn check_scroll(s: &mut Sim, i: usize, chomp: i32, chew: i32, n: usize) -> Vec<&'static str> {
    let en = enemy(s, i);
    let mut log: Vec<&'static str> = Vec::new();
    for _ in 0..n {
        let str_before = strength(s, en);
        let r = turn(s);
        let (_, mv, dmg) = r[i];
        match mv {
            "CHOMP" => assert_eq!(dmg, chomp + str_before),
            "CHEW" => assert_eq!(dmg, 2 * (chew + str_before)),
            "MORE_TEETH" => {
                assert_eq!(dmg, 0);
                assert_eq!(strength(s, en), str_before + 2);
            }
            other => panic!("unexpected move {other}"),
        }
        log.push(mv);
    }
    for w in log.windows(2) {
        match w[0] {
            "CHOMP" => assert_eq!(w[1], "MORE_TEETH"),
            "MORE_TEETH" => assert_eq!(w[1], "CHEW"),
            _ => assert!(w[1] == "CHOMP" || w[1] == "CHEW"),
        }
    }
    for w in log.windows(3) {
        assert!(!(w[0] == "CHEW" && w[1] == "CHEW" && w[2] == "CHEW"), "Chew repeats at most twice: {log:?}");
    }
    log
}

#[test]
fn scrolls_of_biting_weak_staggers_the_starting_moves() {
    const STARTS: [&str; 3] = ["CHOMP", "CHEW", "MORE_TEETH"];
    let mut seen_num = [false; 3];
    let mut chew_twice = false;
    let mut chew_once = false;
    for (asc, chomp, chew, hp_range) in [(0, 14, 5, 30..=37), (10, 16, 6, 33..=39)] {
        for i in 0..8 {
            let s = encounter(&format!("SB{i}"), EncounterId::ScrollsOfBitingWeak, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::ScrollOfBiting; 3]);
            let num = encounter_rng(&s, EncounterId::ScrollsOfBitingWeak).next_int(3) as usize;
            seen_num[num] = true;
            assert_eq!(moves(&s), vec![STARTS[num], STARTS[(num + 1) % 3], STARTS[(num + 2) % 3]]);
            for e in 0..3 {
                let en = enemy(&s, e);
                assert!(hp_range.contains(&hp(&s, en)));
                assert_eq!(power(&s, en, PowerId::PaperCutsPower), 2);
            }
            for e in 0..3 {
                let mut s3 = s.clone();
                let log = check_scroll(&mut s3, e, chomp, chew, 12);
                for w in log.windows(3) {
                    chew_twice |= w[0] == "CHEW" && w[1] == "CHEW";
                    chew_once |= w[0] != "CHEW" && w[1] == "CHEW" && w[2] == "CHOMP";
                }
            }
        }
    }
    assert!(seen_num.iter().all(|b| *b), "all three rotations occur over the seeds");
    assert!(chew_twice && chew_once, "both branches of the random state are taken");
}

#[test]
fn scrolls_of_biting_normal_adds_a_fourth_scroll_that_buffs_first() {
    const STARTS: [&str; 3] = ["CHOMP", "CHEW", "MORE_TEETH"];
    for asc in [0, 10] {
        for i in 0..6 {
            let s = encounter(&format!("SN{i}"), EncounterId::ScrollsOfBitingNormal, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::ScrollOfBiting; 4]);
            let num = encounter_rng(&s, EncounterId::ScrollsOfBitingNormal).next_int(3) as usize;
            assert_eq!(moves(&s), vec![STARTS[num], STARTS[(num + 1) % 3], STARTS[(num + 2) % 3], "MORE_TEETH"]);
        }
    }
}

#[test]
fn paper_cuts_removes_max_hp_per_unblocked_hit() {
    // Starter move 1: Chew (two hits).
    let mut s = tank_with("GL", 0, &[(DEF, 0); 5]);
    fight(&mut s, &[MonsterId::ScrollOfBiting]);
    let en = enemy(&s, 0);
    assert_eq!(next_move(&s, en), "CHOMP", "StarterMoveIdx defaults to 0");
    assert_eq!(s.g.creature(P).max_hp, 9999);
    end_turns(&mut s, 1);
    assert_eq!(s.g.creature(P).max_hp, 9997, "one unblocked Chomp: 2 max HP");
    assert_eq!(player_hp(&s), 9999 - 14);
    // More Teeth: nothing.
    end_turns(&mut s, 1);
    assert_eq!(s.g.creature(P).max_hp, 9997);
    // Chew: two hits of 5 + 2.
    assert_eq!(next_move(&s, en), "CHEW");
    end_turns(&mut s, 1);
    assert_eq!(s.g.creature(P).max_hp, 9993);
    assert_eq!(player_hp(&s), 9999 - 14 - 14);
    // A fully blocked hit costs nothing; unpowered damage from the scroll costs nothing either.
    let before = s.g.creature(P).max_hp;
    s.with_cx(|cx| {
        CreatureCmd::gain_block(cx, P, Dec::from_i32(50), ValueProp::UNPOWERED, None)?;
        CreatureCmd::damage_one(cx, P, Dec::from_i32(10), ValueProp::MOVE, Some(en), None)?;
        CreatureCmd::lose_block(cx, P, Dec::from_i32(999))?;
        CreatureCmd::damage_one(cx, P, Dec::from_i32(10), ValueProp::UNPOWERED, Some(en), None).map(|_| ())
    });
    assert_eq!(s.g.creature(P).max_hp, before);
    // A powered hit by someone else costs nothing.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(10), ValueProp::MOVE, None, None).map(|_| ()));
    assert_eq!(s.g.creature(P).max_hp, before);
    // Max HP below current HP drags current HP down.
    // (The scroll has 2 Strength: 1 + 2 damage against 2 block is one point of unblocked damage.)
    s.with_cx(|cx| {
        CreatureCmd::heal(cx, P, Dec::from_i32(99999))?;
        CreatureCmd::gain_block(cx, P, Dec::from_i32(2), ValueProp::UNPOWERED, None)?;
        CreatureCmd::damage_one(cx, P, Dec::from_i32(1), ValueProp::MOVE, Some(en), None).map(|_| ())
    });
    assert_eq!(s.g.creature(P).max_hp, before - 2);
    assert_eq!(player_hp(&s), before - 2, "before - 1 from the hit, then pulled down to the new maximum");
}

// ------------------------------------------------------------------ normal encounters

#[test]
fn frog_knight_lashes_strikes_and_rallies() {
    for (asc, lash, strike, plating, max_hp) in [(0, 13, 21, 15, 191), (10, 14, 23, 19, 199)] {
        let mut s = encounter("GL", EncounterId::FrogKnightNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::FrogKnight]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::PlatingPower), plating);
        assert_eq!(observe(&mut s, 0, 1), vec![("TONGUE_LASH", lash)]);
        assert_eq!(power(&s, P, PowerId::FrailPower), 2);
        assert_eq!(
            observe(&mut s, 0, 5),
            vec![("STRIKE_DOWN_EVIL", strike), ("FOR_THE_QUEEN", 0), ("TONGUE_LASH", lash + 5), ("STRIKE_DOWN_EVIL", strike + 5), ("FOR_THE_QUEEN", 0)]
        );
        assert_eq!(strength(&s, en), 10);
        assert_eq!(next_move(&s, en), "TONGUE_LASH");
    }
}

#[test]
fn frog_knight_beetle_charges_once_below_half_health() {
    for (asc, lash, strike, charge, max_hp) in [(0, 13, 21, 35, 191), (10, 14, 23, 40, 199)] {
        let mut s = encounter("GL", EncounterId::FrogKnightNormal, asc);
        let en = enemy(&s, 0);
        end_turns(&mut s, 2);
        assert_eq!(next_move(&s, en), "FOR_THE_QUEEN");
        // Exactly half (integer division) is not below half.
        s.g.creature_mut(en).block = 0;
        s.g.creature_mut(en).hp = max_hp / 2;
        let mut at_half = s.clone();
        end_turns(&mut at_half, 1);
        assert_eq!(next_move(&at_half, en), "TONGUE_LASH");
        s.g.creature_mut(en).hp = max_hp / 2 - 1;
        end_turns(&mut s, 1);
        assert_eq!(next_move(&s, en), "BEETLE_CHARGE");
        assert_eq!(single_attack(&s, en), Some(charge));
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![
                ("BEETLE_CHARGE", charge + 5),
                ("TONGUE_LASH", lash + 5),
                ("STRIKE_DOWN_EVIL", strike + 5),
                ("FOR_THE_QUEEN", 0),
                ("TONGUE_LASH", lash + 10),
                ("STRIKE_DOWN_EVIL", strike + 10)
            ]
        );
        assert!(hp(&s, en) < max_hp / 2, "still below half, but it has already charged");
    }
}

#[test]
fn globe_head_slaps_strikes_and_bursts() {
    for (asc, thunder, slap, burst, max_hp) in [(0, 6, 13, 16, 148), (10, 7, 14, 17, 158)] {
        let mut s = encounter("GL", EncounterId::GlobeHeadNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::GlobeHead]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::GalvanicPower), 6);
        assert_eq!(observe(&mut s, 0, 1), vec![("SHOCKING_SLAP", slap)]);
        assert_eq!(power(&s, P, PowerId::FrailPower), 2);
        assert_eq!(multi_attack(&s, en), Some((thunder, 3)));
        assert_eq!(
            observe(&mut s, 0, 5),
            vec![("THUNDER_STRIKE", 3 * thunder), ("GALVANIC_BURST", burst), ("SHOCKING_SLAP", slap + 2), ("THUNDER_STRIKE", 3 * (thunder + 2)), ("GALVANIC_BURST", burst + 2)]
        );
        assert_eq!(strength(&s, en), 4);
    }
}

#[test]
fn owl_magistrate_takes_flight_before_its_verdict() {
    for (asc, scrutiny, verdict, max_hp) in [(0, 16, 33, 231), (10, 17, 36, 247)] {
        let mut s = encounter("GL", EncounterId::OwlMagistrateNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::OwlMagistrate]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(observe(&mut s, 0, 3), vec![("MAGISTRATE_SCRUTINY", scrutiny), ("PECK_ASSAULT", 6 * 4), ("JUDICIAL_FLIGHT", 0)]);
        assert_eq!(power(&s, en, PowerId::SoarPower), 1);
        // Soar: powered attacks against the owl deal 50%; other damage is unchanged.
        let h = hp(&s, en);
        hit(&mut s, en, 11);
        assert_eq!(hp(&s, en), h - 5, "11 * 0.5 = 5.5");
        s.with_cx(|cx| CreatureCmd::damage_one(cx, en, Dec::from_i32(11), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
        assert_eq!(hp(&s, en), h - 5 - 11);
        assert_eq!(observe(&mut s, 0, 1), vec![("VERDICT", verdict)]);
        assert_eq!(power(&s, en, PowerId::SoarPower), 0);
        assert!(power(&s, P, PowerId::VulnerablePower) >= 3, "Vulnerable 4, possibly ticked once");
        let h = hp(&s, en);
        hit(&mut s, en, 11);
        assert_eq!(hp(&s, en), h - 11);
        // The player is Vulnerable now: each hit is 1.5x, truncated per hit.
        assert_eq!(observe(&mut s, 0, 2), vec![("MAGISTRATE_SCRUTINY", scrutiny * 3 / 2), ("PECK_ASSAULT", 6 * 6)]);
        assert_eq!(next_move(&s, en), "JUDICIAL_FLIGHT");
    }
}

#[test]
fn slimed_berserker_vomits_pummels_hugs_and_smothers() {
    for (asc, pummel, smother, max_hp) in [(0, 4, 30, 261), (10, 5, 33, 281)] {
        let mut s = encounter("GL", EncounterId::SlimedBerserkerNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::SlimedBerserker]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(status_intent(&s, en), Some(10));
        assert_eq!(observe(&mut s, 0, 1), vec![("VOMIT_ICHOR_MOVE", 0)]);
        assert_eq!(count(&s, PileType::Discard, CardId::Slimed), 10);
        assert_eq!(observe(&mut s, 0, 2), vec![("FURIOUS_PUMMELING_MOVE", 4 * pummel), ("LEECHING_HUG_MOVE", 0)]);
        assert_eq!(power(&s, P, PowerId::WeakPower), 3);
        assert_eq!(strength(&s, en), 3);
        assert_eq!(observe(&mut s, 0, 3), vec![("SMOTHER_MOVE", smother + 3), ("VOMIT_ICHOR_MOVE", 0), ("FURIOUS_PUMMELING_MOVE", 4 * (pummel + 3))]);
        assert_eq!(count_all(&s, CardId::Slimed), 20);
    }
}

#[test]
fn the_lost_steals_strength_and_the_forgotten_steals_dexterity() {
    for (asc, lasers, dread, lost_hp, forgotten_hp) in [(0, 4, 13, 93, 106), (10, 5, 15, 99, 111)] {
        let mut s = encounter("GL", EncounterId::TheLostAndForgottenNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::TheLost, MonsterId::TheForgotten]);
        let (lost, forgotten) = (enemy(&s, 0), enemy(&s, 1));
        assert_eq!(hp(&s, lost), lost_hp);
        assert_eq!(hp(&s, forgotten), forgotten_hp);
        assert_eq!(power(&s, lost, PowerId::PossessStrengthPower), 1);
        assert_eq!(power(&s, forgotten, PowerId::PossessSpeedPower), 1);
        assert_eq!(single_attack(&s, forgotten), None);
        let r = turn(&mut s);
        assert_eq!(r, vec![(lost, "DEBILITATING_SMOG", 0), (forgotten, "MIASMA", 0)]);
        assert_eq!(strength(&s, P), -2);
        assert_eq!(strength(&s, lost), 2);
        assert_eq!(power(&s, P, PowerId::DexterityPower), -2);
        assert_eq!(power(&s, forgotten, PowerId::DexterityPower), 2);
        assert_eq!(block(&s, forgotten), 8);
        // Dread's intent (and damage) adds the Forgotten's own Dexterity.
        assert_eq!(single_attack(&s, forgotten), Some(dread + 2));
        let r = turn(&mut s);
        assert_eq!(r, vec![(lost, "EYE_LASERS", 2 * (lasers + 2)), (forgotten, "DREAD", dread + 2)]);
        let r = turn(&mut s);
        assert_eq!(r, vec![(lost, "DEBILITATING_SMOG", 0), (forgotten, "MIASMA", 0)]);
        assert_eq!(strength(&s, P), -4);
        assert_eq!(power(&s, P, PowerId::DexterityPower), -4);
        let r = turn(&mut s);
        assert_eq!(r, vec![(lost, "EYE_LASERS", 2 * (lasers + 4)), (forgotten, "DREAD", dread + 4)]);
        let r = turn(&mut s);
        assert_eq!(r, vec![(lost, "DEBILITATING_SMOG", 0), (forgotten, "MIASMA", 0)]);
        let r = turn(&mut s);
        assert_eq!(r, vec![(lost, "EYE_LASERS", 2 * (lasers + 6)), (forgotten, "DREAD", dread + 6)]);
        // Killing a thief returns what it stole.
        assert_eq!(strength(&s, P), -6);
        hit(&mut s, lost, 999);
        assert_eq!(strength(&s, P), 0);
        assert_eq!(power(&s, P, PowerId::DexterityPower), -6);
        hit(&mut s, forgotten, 999);
        assert_eq!(power(&s, P, PowerId::DexterityPower), 0);
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn possess_powers_only_count_what_their_owner_took_from_the_player() {
    let mut s = tank("GL", 0);
    fight(&mut s, &[MonsterId::TheLost, MonsterId::TheForgotten, MonsterId::BigDummy]);
    let (lost, forgotten) = (enemy(&s, 0), enemy(&s, 1));
    // Strength lost to someone else, Strength gained from the Lost, and Strength the Lost takes from a monster
    // are not recorded.
    use sts2::core::prelude::PowerCmd;
    s.with_cx(|cx| {
        PowerCmd::apply(cx, PowerId::StrengthPower, P, Dec::from_i32(-3), None, None)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, P, Dec::from_i32(-5), Some(forgotten), None)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, P, Dec::from_i32(4), Some(lost), None)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, forgotten, Dec::from_i32(-1), Some(lost), None)?;
        PowerCmd::apply(cx, PowerId::DexterityPower, P, Dec::from_i32(-7), Some(lost), None)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, P, Dec::from_i32(-2), Some(lost), None).map(|_| ())
    });
    assert_eq!(strength(&s, P), -6);
    hit(&mut s, lost, 999);
    assert_eq!(strength(&s, P), -4, "only the 2 the Lost took come back");
    assert_eq!(power(&s, P, PowerId::DexterityPower), -7);
    hit(&mut s, forgotten, 999);
    assert_eq!(power(&s, P, PowerId::DexterityPower), -7, "the Forgotten took none");
}

#[test]
fn construct_menagerie_normal_spawns_a_punch_construct_and_two_cubexes() {
    for asc in [0, 10] {
        let s = encounter("GL", EncounterId::ConstructMenagerieNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::PunchConstruct, MonsterId::CubexConstruct, MonsterId::CubexConstruct]);
        // The encounter sets no fields: the Punch Construct starts with its default move.
        assert_eq!(s.g.monster(enemy(&s, 0)).state, [0; 8]);
    }
}

// ------------------------------------------------------------------ axebot / stock

#[test]
fn axebot_alternates_uppercut_and_one_two() {
    for (asc, uppercut, one_two, hp_range) in [(0, 12, 9, 70..=78), (10, 14, 10, 76..=86)] {
        let mut s = encounter("GL", EncounterId::AxebotsNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::Axebot]);
        let en = enemy(&s, 0);
        assert_eq!(slot(&s, en), Some("front"));
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(power(&s, en, PowerId::StockPower), 2);
        assert_eq!(observe(&mut s, 0, 1), vec![("HAMMER_UPPERCUT_MOVE", uppercut)]);
        assert_eq!(power(&s, P, PowerId::WeakPower), 2);
        assert_eq!(power(&s, P, PowerId::FrailPower), 2);
        assert_eq!(multi_attack(&s, en), Some((one_two, 2)));
        assert_eq!(
            observe(&mut s, 0, 5),
            vec![
                ("ONE_TWO_MOVE", 2 * one_two),
                ("HAMMER_UPPERCUT_MOVE", uppercut),
                ("ONE_TWO_MOVE", 2 * one_two),
                ("HAMMER_UPPERCUT_MOVE", uppercut),
                ("ONE_TWO_MOVE", 2 * one_two)
            ]
        );
    }
}

#[test]
fn stock_respawns_the_axebot_twice_with_a_boot_up() {
    for (asc, uppercut, one_two, boot_block, boot_str, hp_range) in [(0, 12, 9, 10, 3, 70..=78), (10, 14, 10, 15, 4, 76..=86)] {
        let mut s = encounter("GL", EncounterId::AxebotsNormal, asc);
        let first = enemy(&s, 0);
        end_turns(&mut s, 1);
        // First death: a new Axebot with Stock 1 takes the slot and boots up.
        hit(&mut s, first, 999);
        assert!(s.in_combat());
        assert_eq!(monster_ids(&s), vec![MonsterId::Axebot]);
        let second = enemy(&s, 0);
        assert_ne!(second, first);
        assert_eq!(slot(&s, second), Some("front"));
        assert!(hp_range.contains(&hp(&s, second)));
        assert_eq!(power(&s, second, PowerId::StockPower), 1);
        assert_eq!(next_move(&s, second), "BOOT_UP_MOVE");
        assert!(matches!(monster::intents(&s.g, second)[..], [Intent::Defend, Intent::Buff]));
        // Spawned on the player's turn: it acts on the next enemy turn. Strength = gain * (2 - stock).
        assert_eq!(observe(&mut s, 0, 1), vec![("BOOT_UP_MOVE", 0)]);
        assert_eq!(block(&s, second), boot_block);
        assert_eq!(strength(&s, second), boot_str);
        assert_eq!(
            observe(&mut s, 0, 3),
            vec![("HAMMER_UPPERCUT_MOVE", uppercut + boot_str), ("ONE_TWO_MOVE", 2 * (one_two + boot_str)), ("HAMMER_UPPERCUT_MOVE", uppercut + boot_str)]
        );
        // Second death: Stock 0, so no Stock power, and twice the Strength.
        hit(&mut s, second, 999);
        assert!(s.in_combat());
        let third = enemy(&s, 0);
        assert_ne!(third, second);
        assert_eq!(monster_ids(&s), vec![MonsterId::Axebot]);
        assert_eq!(power(&s, third, PowerId::StockPower), 0);
        assert_eq!(observe(&mut s, 0, 2), vec![("BOOT_UP_MOVE", 0), ("HAMMER_UPPERCUT_MOVE", uppercut + 2 * boot_str)]);
        assert_eq!(strength(&s, third), 2 * boot_str);
        // Third death ends the combat.
        hit(&mut s, third, 999);
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn stock_respawn_outside_an_encounter_has_no_slot() {
    let mut s = solo(MonsterId::Axebot, 0);
    let first = enemy(&s, 0);
    assert_eq!(next_move(&s, first), "HAMMER_UPPERCUT_MOVE");
    hit(&mut s, first, 999);
    let second = enemy(&s, 0);
    assert_eq!(slot(&s, second), None);
    assert_eq!(s.g.monster(second).state[..2], [1, 1], "StockAmount override = 2 - 1");
    assert_eq!(power(&s, second, PowerId::StockPower), 1);
    assert_eq!(next_move(&s, second), "BOOT_UP_MOVE");
}

// ------------------------------------------------------------------ fabricator and its bots

const DEFENSE_BOTS: [MonsterId; 2] = [MonsterId::Guardbot, MonsterId::Noisebot];
const AGGRO_BOTS: [MonsterId; 2] = [MonsterId::Zapbot, MonsterId::Stabbot];

#[test]
fn fabricator_builds_bots_until_the_room_is_full() {
    let mut seen_moves: Vec<&'static str> = Vec::new();
    let mut seen_bots: Vec<MonsterId> = Vec::new();
    for (asc, strike, disintegrate, max_hp) in [(0, 18, 11, 150), (10, 21, 13, 155)] {
        for seed in 0..8 {
            let mut s = encounter(&format!("FAB{seed}"), EncounterId::FabricatorNormal, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::Fabricator]);
            let fab = enemy(&s, 0);
            assert_eq!(slot(&s, fab), Some("fabricator"));
            assert_eq!(hp(&s, fab), max_hp);
            assert_ne!(next_move(&s, fab), "DISINTEGRATE_MOVE");
            let mut spawned: Vec<MonsterId> = Vec::new();
            for t in 0..10 {
                // Every third turn, clear the bots so that it keeps fabricating.
                if t % 3 == 2 {
                    let bots: Vec<CreatureId> = s.g.combat().enemies.iter().copied().filter(|c| *c != fab).collect();
                    for b in bots {
                        hit(&mut s, b, 999);
                    }
                    assert_eq!(monster_ids(&s), vec![MonsterId::Fabricator]);
                }
                let before: Vec<CreatureId> = s.g.combat().enemies.clone();
                let mv = next_move(&s, fab);
                let from = history_len(&s);
                s.step(Action::EndTurn);
                let dmg = dealt_since(&s, from, fab);
                let new: Vec<CreatureId> = s.g.combat().enemies.iter().copied().filter(|c| !before.contains(c)).collect();
                let new_ids: Vec<MonsterId> = new.iter().map(|c| s.g.monster(*c).id).collect();
                match mv {
                    "FABRICATE_MOVE" => {
                        assert_eq!(dmg, 0);
                        assert_eq!(new_ids.len(), 2);
                        // Creation order: the defensive bot, then the aggressive one (the list itself is in slot order).
                        let (a, b) = if new[0].0 < new[1].0 { (new_ids[0], new_ids[1]) } else { (new_ids[1], new_ids[0]) };
                        assert!(DEFENSE_BOTS.contains(&a), "{a:?}");
                        assert!(AGGRO_BOTS.contains(&b), "{b:?}");
                        spawned.push(a);
                        spawned.push(b);
                    }
                    "FABRICATING_STRIKE_MOVE" => {
                        assert_eq!(dmg, strike);
                        assert_eq!(new_ids.len(), 1);
                        assert!(AGGRO_BOTS.contains(&new_ids[0]));
                        spawned.push(new_ids[0]);
                    }
                    "DISINTEGRATE_MOVE" => {
                        assert_eq!(dmg, disintegrate);
                        assert!(new_ids.is_empty());
                        assert!(before.len() >= 4 || t % 3 == 2, "only rolled with four or more living teammates");
                    }
                    other => panic!("unexpected move {other}"),
                }
                seen_moves.push(mv);
                for c in &new {
                    assert_eq!(power(&s, *c, PowerId::MinionPower), 1);
                    assert!(slot(&s, *c).is_some_and(|n| n.starts_with("bot")), "{:?}", slot(&s, *c));
                }
                // Slots are never shared.
                let mut slots: Vec<&str> = s.g.combat().enemies.iter().map(|c| slot(&s, *c).unwrap()).collect();
                slots.sort();
                slots.dedup();
                assert_eq!(slots.len(), s.g.combat().enemies.len());
                // CanFabricate is checked when the next move is rolled.
                let can_fabricate = s.g.combat().enemies.len() < 4;
                assert_eq!(next_move(&s, fab) != "DISINTEGRATE_MOVE", can_fabricate);
            }
            // `_lastSpawned` is excluded from the next pick, whatever its category.
            for w in spawned.windows(2) {
                assert_ne!(w[0], w[1], "{spawned:?}");
            }
            seen_bots.extend(spawned);
            // The bots are minions: they die with the Fabricator.
            let h = hp(&s, fab) + block(&s, fab);
            hit(&mut s, fab, h + 1);
            assert_eq!(s.context(), Context::CombatOver { victory: true });
        }
    }
    for m in ["FABRICATE_MOVE", "FABRICATING_STRIKE_MOVE", "DISINTEGRATE_MOVE"] {
        assert!(seen_moves.contains(&m), "{m} never rolled");
    }
    for b in DEFENSE_BOTS.iter().chain(AGGRO_BOTS.iter()) {
        assert!(seen_bots.contains(b), "{b:?} never built");
    }
}

#[test]
fn fabricator_picks_its_bots_with_the_monster_ai_rng() {
    // One draw for the branch (two equal weights), then one `NextItem` per bot over the options left.
    for seed in 0..6 {
        let mut s = encounter(&format!("FR{seed}"), EncounterId::FabricatorNormal, 0);
        let fab = enemy(&s, 0);
        let mut rng = s.g.rngs[Stream::MonsterAi as usize].clone();
        let expected: Vec<MonsterId> = if next_move(&s, fab) == "FABRICATE_MOVE" {
            vec![rng.next_item(&DEFENSE_BOTS).unwrap(), rng.next_item(&AGGRO_BOTS).unwrap()]
        } else {
            vec![rng.next_item(&AGGRO_BOTS).unwrap()]
        };
        s.step(Action::EndTurn);
        let mut got: Vec<CreatureId> = s.g.combat().enemies.iter().copied().filter(|c| *c != fab).collect();
        got.sort_by_key(|c| c.0);
        assert_eq!(got.iter().map(|c| s.g.monster(*c).id).collect::<Vec<_>>(), expected);
        // Slots fill in declaration order: bot1, then bot2.
        assert_eq!(slot(&s, got[0]), Some("bot1"));
        if got.len() > 1 {
            assert_eq!(slot(&s, got[1]), Some("bot2"));
        }
    }
}

#[test]
fn zapbot_gains_strength_from_high_voltage() {
    for (asc, zap, hp_range) in [(0, 14, 18..=23), (10, 15, 19..=24)] {
        let mut s = solo(MonsterId::Zapbot, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(power(&s, en, PowerId::HighVoltagePower), 2);
        assert_eq!(strength(&s, en), 0, "nothing at the end of the player's turn");
        assert_eq!(observe(&mut s, 0, 6), vec![("ZAP", zap), ("ZAP", zap + 2), ("ZAP", zap + 4), ("ZAP", zap + 6), ("ZAP", zap + 8), ("ZAP", zap + 10)]);
        assert_eq!(strength(&s, en), 12);
    }
}

#[test]
fn stabbot_stabs_and_frails() {
    for (asc, stab, hp_range) in [(0, 11, 18..=23), (10, 12, 19..=24)] {
        let mut s = solo(MonsterId::Stabbot, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(observe(&mut s, 0, 1), vec![("STAB_MOVE", stab)]);
        assert_eq!(power(&s, P, PowerId::FrailPower), 1);
        assert_eq!(observe(&mut s, 0, 5), vec![("STAB_MOVE", stab); 5]);
        assert!(power(&s, P, PowerId::FrailPower) >= 1);
    }
}

#[test]
fn guardbot_shields_the_fabricator() {
    for (asc, hp_range) in [(0, 16..=20), (10, 17..=21)] {
        // Alone it has nobody to guard.
        let mut s = solo(MonsterId::Guardbot, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert!(matches!(monster::intents(&s.g, en)[..], [Intent::Defend]));
        assert_eq!(observe(&mut s, 0, 6), vec![("GUARD_MOVE", 0); 6]);
        assert_eq!(block(&s, en), 0);
        // With Fabricators around, each of them gets 15 block (unpowered) and the Guardbot none.
        let mut s = tank("GL", asc);
        fight(&mut s, &[MonsterId::Guardbot, MonsterId::Fabricator, MonsterId::BigDummy, MonsterId::Fabricator]);
        let ids: Vec<CreatureId> = s.g.combat().enemies.clone();
        end_turns(&mut s, 1);
        assert_eq!(block(&s, ids[0]), 0);
        assert_eq!(block(&s, ids[1]), 15);
        assert_eq!(block(&s, ids[2]), 0);
        assert_eq!(block(&s, ids[3]), 15);
    }
}

#[test]
fn noisebot_adds_dazed_to_discard_and_draw() {
    for (asc, hp_range) in [(0, 18..=23), (10, 19..=24)] {
        let mut s = solo(MonsterId::Noisebot, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(status_intent(&s, en), Some(2));
        let draw_before = s.g.combat().pcs[0].draw.len();
        let from = history_len(&s);
        assert_eq!(observe(&mut s, 0, 1), vec![("NOISE_MOVE", 0)]);
        // One into the discard pile, one at a random spot of the draw pile (then the new hand is drawn).
        let generated: Vec<CardUid> = s.g.combat().history.entries[from..]
            .iter()
            .filter_map(|e| match &e.kind {
                HistoryKind::CardGenerated { card, by_player } => {
                    assert!(!by_player);
                    Some(*card)
                }
                _ => None,
            })
            .collect();
        assert_eq!(generated.len(), 2);
        assert_eq!(s.g.card(generated[0]).id, CardId::Dazed);
        assert_eq!(s.g.card(generated[0]).pile, PileType::Discard);
        assert_ne!(s.g.card(generated[1]).pile, PileType::Discard);
        assert_eq!(s.g.combat().pcs[0].draw.len() + s.g.combat().pcs[0].hand.len(), draw_before + 1);
        assert_eq!(observe(&mut s, 0, 5), vec![("NOISE_MOVE", 0); 5]);
        assert_eq!(count_all(&s, CardId::Dazed), 12);
    }
}

// ------------------------------------------------------------------ elites

fn check_flail_knight(log: &[&'static str]) {
    assert_eq!(log[0], "RAM_MOVE");
    for w in log.windows(2) {
        assert!(!(w[0] == "WAR_CHANT" && w[1] == "WAR_CHANT"), "War Chant cannot repeat: {log:?}");
    }
    for w in log.windows(3) {
        assert!(!(w[0] == w[1] && w[1] == w[2]), "no move three times in a row: {log:?}");
    }
}

#[test]
fn flail_knight_rams_first_then_picks_at_random() {
    let mut seen: Vec<&'static str> = Vec::new();
    let mut doubles: Vec<&'static str> = Vec::new();
    for (asc, flail, ram, max_hp) in [(0, 9, 15, 101), (10, 10, 17, 108)] {
        for seed in 0..10 {
            let mut s = solo_seed(&format!("FK{seed}"), MonsterId::FlailKnight, asc);
            let en = enemy(&s, 0);
            assert_eq!(hp(&s, en), max_hp);
            let mut log = Vec::new();
            for _ in 0..14 {
                let str_before = strength(&s, en);
                let (mv, dmg) = observe(&mut s, 0, 1)[0];
                match mv {
                    "RAM_MOVE" => assert_eq!(dmg, ram + str_before),
                    "FLAIL_MOVE" => assert_eq!(dmg, 2 * (flail + str_before)),
                    "WAR_CHANT" => {
                        assert_eq!(dmg, 0);
                        assert_eq!(strength(&s, en), str_before + 3);
                    }
                    other => panic!("unexpected move {other}"),
                }
                log.push(mv);
            }
            check_flail_knight(&log);
            for w in log.windows(2) {
                if w[0] == w[1] {
                    doubles.push(w[0]);
                }
            }
            seen.extend(log);
        }
    }
    for m in ["RAM_MOVE", "FLAIL_MOVE", "WAR_CHANT"] {
        assert!(seen.contains(&m), "{m} never rolled");
    }
    assert!(doubles.contains(&"RAM_MOVE") && doubles.contains(&"FLAIL_MOVE"), "attacks may repeat once");
}

#[test]
fn spectral_knight_hexes_slashes_then_mixes_slash_and_flame() {
    let mut seen: Vec<&'static str> = Vec::new();
    let mut double_slash = false;
    for (asc, slash, flame, max_hp) in [(0, 15, 3, 93), (10, 17, 4, 97)] {
        for seed in 0..8 {
            let mut s = solo_seed(&format!("SK{seed}"), MonsterId::SpectralKnight, asc);
            let en = enemy(&s, 0);
            assert_eq!(hp(&s, en), max_hp);
            assert_eq!(observe(&mut s, 0, 1), vec![("HEX", 0)]);
            assert_eq!(power(&s, P, PowerId::HexPower), 2);
            assert_eq!(observe(&mut s, 0, 1), vec![("SOUL_SLASH", slash)]);
            let mut log = vec!["SOUL_SLASH"];
            for _ in 0..12 {
                let (mv, dmg) = observe(&mut s, 0, 1)[0];
                match mv {
                    "SOUL_SLASH" => assert_eq!(dmg, slash),
                    "SOUL_FLAME" => assert_eq!(dmg, 3 * flame),
                    other => panic!("unexpected move {other}"),
                }
                log.push(mv);
            }
            for w in log.windows(2) {
                assert!(!(w[0] == "SOUL_FLAME" && w[1] == "SOUL_FLAME"), "Soul Flame cannot repeat: {log:?}");
                double_slash |= w[0] == "SOUL_SLASH" && w[1] == "SOUL_SLASH";
            }
            for w in log.windows(3) {
                assert!(!(w[0] == "SOUL_SLASH" && w[1] == "SOUL_SLASH" && w[2] == "SOUL_SLASH"), "Soul Slash repeats at most twice: {log:?}");
            }
            seen.extend(log);
        }
    }
    assert!(seen.contains(&"SOUL_FLAME") && double_slash);
}

#[test]
fn magi_knight_shields_dampens_and_bombs() {
    for (asc, shield, shield_block, spear, bomb, max_hp) in [(0, 6, 5, 10, 35, 82), (10, 7, 9, 11, 40, 89)] {
        let mut s = solo(MonsterId::MagiKnight, asc);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(observe(&mut s, 0, 1), vec![("POWER_SHIELD_MOVE", shield)]);
        assert_eq!(block(&s, en), shield_block);
        assert_eq!(observe(&mut s, 0, 1), vec![("DAMPEN_MOVE", 0)]);
        assert_eq!(power(&s, P, PowerId::DampenPower), 1);
        assert_eq!(block(&s, en), 0);
        assert_eq!(observe(&mut s, 0, 2), vec![("RAM_MOVE", spear), ("PREP_MOVE", 0)]);
        assert_eq!(block(&s, en), shield_block);
        assert_eq!(observe(&mut s, 0, 4), vec![("MAGIC_BOMB", bomb), ("RAM_MOVE", spear), ("PREP_MOVE", 0), ("MAGIC_BOMB", bomb)]);
    }
}

fn upgrades(sim: &Sim) -> Vec<u8> {
    let cb = sim.g.combat();
    let mut v: Vec<(CardUid, u8)> = [&cb.pcs[0].hand, &cb.pcs[0].draw, &cb.pcs[0].discard, &cb.pcs[0].exhaust].iter().flat_map(|p| p.iter().map(|c| (*c, sim.g.card(*c).upgrade))).collect();
    v.sort_by_key(|(c, _)| c.0);
    v.into_iter().map(|(_, u)| u).collect()
}

#[test]
fn dampen_downgrades_cards_until_every_caster_is_dead() {
    let deck = [(STRIKE, 1), (STRIKE, 0), (DEF, 1), (DEF, 1), (DEF, 0), (STRIKE, 1), (DEF, 0)];
    let mut s = tank_with("GL", 0, &deck);
    fight(&mut s, &[MonsterId::MagiKnight, MonsterId::MagiKnight, MonsterId::TenHpMonster, MonsterId::BigDummy]);
    let (a, b, dummy) = (enemy(&s, 0), enemy(&s, 1), enemy(&s, 2));
    let before = upgrades(&s);
    assert_eq!(before.iter().filter(|u| **u == 1).count(), 4);
    end_turns(&mut s, 1);
    assert_eq!(upgrades(&s), before);
    // Both knights cast Dampen: one power, two casters.
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DampenPower), 1);
    assert_eq!(s.g.get_power_instances(P, PowerId::DampenPower).len(), 1);
    assert_eq!(upgrades(&s), vec![0; 7]);
    let dampen = s.g.get_power(P, PowerId::DampenPower).unwrap();
    assert_eq!(s.g.power(dampen).cards.len(), 4);
    // Deaths of others, or of one caster only, change nothing.
    hit(&mut s, dummy, 99999);
    assert_eq!(upgrades(&s), vec![0; 7]);
    hit(&mut s, a, 999);
    assert_eq!(power(&s, P, PowerId::DampenPower), 1);
    assert_eq!(upgrades(&s), vec![0; 7]);
    // The last caster's death removes the power and restores the upgrades (the combat goes on: `CardCmd.Upgrade`
    // does nothing once the combat is ending).
    hit(&mut s, b, 999);
    assert!(s.in_combat());
    assert_eq!(power(&s, P, PowerId::DampenPower), 0);
    assert_eq!(upgrades(&s), before);
}

#[test]
fn dampen_from_a_single_knight_ends_with_it() {
    let deck = [(STRIKE, 1), (DEF, 1), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut s = tank_with("GL", 0, &deck);
    fight(&mut s, &[MonsterId::MagiKnight, MonsterId::BigDummy]);
    let knight = enemy(&s, 0);
    end_turns(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::DampenPower), 1);
    assert_eq!(upgrades(&s), vec![0; 5]);
    // Cards upgraded after Dampen landed are not touched by its removal; downgraded ones come back.
    hit(&mut s, knight, 999);
    assert_eq!(power(&s, P, PowerId::DampenPower), 0);
    assert_eq!(upgrades(&s), vec![1, 1, 0, 0, 0]);
    // A second Dampen (no knight left) cannot happen; the dummy's death does nothing.
    assert!(s.in_combat());
}

#[test]
fn knights_elite_fields_flail_spectral_and_magi_knights() {
    for (asc, hps) in [(0, [101, 93, 82]), (10, [108, 97, 89])] {
        for seed in 0..4 {
            let mut s = encounter(&format!("KE{seed}"), EncounterId::KnightsElite, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::FlailKnight, MonsterId::SpectralKnight, MonsterId::MagiKnight]);
            let ids: Vec<CreatureId> = s.g.combat().enemies.clone();
            for (c, h) in ids.iter().zip(hps) {
                assert_eq!(hp(&s, *c), h);
            }
            assert_eq!(moves(&s), vec!["RAM_MOVE", "HEX", "POWER_SHIELD_MOVE"]);
            let mut flail_log = Vec::new();
            let mut magi_log = Vec::new();
            for _ in 0..8 {
                let r = turn(&mut s);
                flail_log.push(r[0].1);
                magi_log.push(r[2].1);
            }
            check_flail_knight(&flail_log);
            assert_eq!(magi_log, vec!["POWER_SHIELD_MOVE", "DAMPEN_MOVE", "RAM_MOVE", "PREP_MOVE", "MAGIC_BOMB", "RAM_MOVE", "PREP_MOVE", "MAGIC_BOMB"]);
            assert_eq!(power(&s, P, PowerId::HexPower), 2);
            assert_eq!(power(&s, P, PowerId::DampenPower), 1);
        }
    }
}

#[test]
fn mecha_knight_charges_then_cycles_flamethrower_windup_cleave() {
    for (asc, charge, cleave, max_hp) in [(0, 25, 35, 300), (10, 30, 40, 320)] {
        let mut s = encounter("GL", EncounterId::MechaKnightElite, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::MechaKnight]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::ArtifactPower), 3);
        assert_eq!(observe(&mut s, 0, 1), vec![("CHARGE_MOVE", charge)]);
        assert_eq!(status_intent(&s, en), Some(4));
        assert_eq!(observe(&mut s, 0, 1), vec![("FLAMETHROWER_MOVE", 0)]);
        assert_eq!(count(&s, PileType::Hand, CardId::Burn), 4, "the Burns go to the hand");
        assert_eq!(s.g.combat().pcs[0].hand.len(), 9);
        assert_eq!(observe(&mut s, 0, 1), vec![("WINDUP_MOVE", 0)]);
        assert_eq!(block(&s, en), 15);
        assert_eq!(strength(&s, en), 5);
        assert_eq!(observe(&mut s, 0, 4), vec![("HEAVY_CLEAVE_MOVE", cleave + 5), ("FLAMETHROWER_MOVE", 0), ("WINDUP_MOVE", 0), ("HEAVY_CLEAVE_MOVE", cleave + 10)]);
        assert_eq!(count_all(&s, CardId::Burn), 8);
        assert_eq!(next_move(&s, en), "FLAMETHROWER_MOVE");
    }
}

#[test]
fn soul_nexus_never_repeats_a_move() {
    let mut seen: Vec<&'static str> = Vec::new();
    for (asc, burn, maelstrom, drain, max_hp) in [(0, 29, 6, 18, 234), (10, 31, 7, 19, 254)] {
        for seed in 0..8 {
            let mut s = encounter(&format!("SX{seed}"), EncounterId::SoulNexusElite, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::SoulNexus]);
            let en = enemy(&s, 0);
            assert_eq!(hp(&s, en), max_hp);
            assert_eq!(next_move(&s, en), "SOUL_BURN_MOVE");
            let mut log = Vec::new();
            for _ in 0..12 {
                let vulnerable = s.g.has_power(P, PowerId::VulnerablePower);
                let (mv, dmg) = observe(&mut s, 0, 1)[0];
                match mv {
                    "SOUL_BURN_MOVE" => assert_eq!(dmg, vs(vulnerable, burn)),
                    "MAELSTROM_MOVE" => assert_eq!(dmg, 4 * vs(vulnerable, maelstrom)),
                    "DRAIN_LIFE_MOVE" => {
                        assert_eq!(dmg, vs(vulnerable, drain));
                        assert!(s.g.has_power(P, PowerId::VulnerablePower));
                        assert!(s.g.has_power(P, PowerId::WeakPower));
                    }
                    other => panic!("unexpected move {other}"),
                }
                log.push(mv);
            }
            for w in log.windows(2) {
                assert_ne!(w[0], w[1], "{log:?}");
            }
            seen.extend(log);
        }
    }
    for m in ["SOUL_BURN_MOVE", "MAELSTROM_MOVE", "DRAIN_LIFE_MOVE"] {
        assert!(seen.contains(&m), "{m} never rolled");
    }
}

fn vs(vulnerable: bool, amount: i32) -> i32 {
    if vulnerable {
        amount * 3 / 2
    } else {
        amount
    }
}

// ------------------------------------------------------------------ bosses: Queen

#[test]
fn queen_binds_then_feeds_the_amalgam_while_it_lives() {
    for (asc, tackle, weak_tackle, queen_hp, amalgam_hp) in [(0, 18, 14, 400, 199), (10, 19, 15, 419, 211)] {
        let mut s = encounter("GL", EncounterId::QueenBoss, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::TorchHeadAmalgam, MonsterId::Queen]);
        let (amalgam, queen) = (enemy(&s, 0), enemy(&s, 1));
        assert_eq!(slot(&s, amalgam), Some("amalgam"));
        assert_eq!(slot(&s, queen), Some("queen"));
        assert_eq!(hp(&s, queen), queen_hp);
        assert_eq!(hp(&s, amalgam), amalgam_hp);
        assert_eq!(power(&s, amalgam, PowerId::MinionPower), 1);
        assert!(matches!(monster::intents(&s.g, queen)[..], [Intent::CardDebuff]));
        let mut amalgam_log = Vec::new();
        let mut queen_log = Vec::new();
        for t in 0..7 {
            let vulnerable = s.g.has_power(P, PowerId::VulnerablePower);
            let str_before = strength(&s, amalgam);
            let r = turn(&mut s);
            let (_, mv, dmg) = r[0];
            match mv {
                "TACKLE_MOVE" | "TACKLE_2_MOVE" => assert_eq!(dmg, vs(vulnerable, tackle + str_before)),
                "TACKLE_3_MOVE" | "TACKLE_4_MOVE" => assert_eq!(dmg, vs(vulnerable, weak_tackle + str_before)),
                "BEAM_MOVE" => assert_eq!(dmg, 3 * vs(vulnerable, 8 + str_before)),
                other => panic!("unexpected move {other}"),
            }
            assert_eq!(r[1].2, 0);
            amalgam_log.push(mv);
            queen_log.push(r[1].1);
            match t {
                0 => assert_eq!(power(&s, P, PowerId::ChainsOfBindingPower), 3),
                1 => {
                    for p in [PowerId::FrailPower, PowerId::WeakPower, PowerId::VulnerablePower] {
                        assert!(power(&s, P, p) >= 98, "{p:?}");
                    }
                }
                _ => {
                    // Burn Bright For Me: +1 Strength for every teammate but herself, 20 block for her.
                    assert_eq!(strength(&s, amalgam), t as i32 - 1);
                    assert_eq!(strength(&s, queen), 0);
                    assert_eq!(block(&s, queen), 20);
                }
            }
        }
        assert_eq!(amalgam_log, vec!["TACKLE_MOVE", "TACKLE_2_MOVE", "BEAM_MOVE", "TACKLE_3_MOVE", "TACKLE_4_MOVE", "BEAM_MOVE", "TACKLE_3_MOVE"]);
        assert_eq!(
            queen_log,
            vec![
                "PUPPET_STRINGS_MOVE",
                "YOU_ARE_MINE_MOVE",
                "BURN_BRIGHT_FOR_ME_MOVE",
                "BURN_BRIGHT_FOR_ME_MOVE",
                "BURN_BRIGHT_FOR_ME_MOVE",
                "BURN_BRIGHT_FOR_ME_MOVE",
                "BURN_BRIGHT_FOR_ME_MOVE"
            ]
        );
    }
}

#[test]
fn queen_enrages_at_once_when_the_amalgam_dies_during_burn_bright() {
    for (asc, off, execution) in [(0, 3, 15), (10, 4, 18)] {
        let mut s = encounter("GL", EncounterId::QueenBoss, asc);
        let (amalgam, queen) = (enemy(&s, 0), enemy(&s, 1));
        end_turns(&mut s, 2);
        assert_eq!(next_move(&s, queen), "BURN_BRIGHT_FOR_ME_MOVE");
        hit(&mut s, amalgam, 9999);
        assert!(s.in_combat());
        assert_eq!(monster_ids(&s), vec![MonsterId::Queen]);
        assert_eq!(next_move(&s, queen), "ENRAGE_MOVE");
        assert!(matches!(monster::intents(&s.g, queen)[..], [Intent::Buff]));
        // The player has Vulnerable 99: every hit is 1.5x, truncated.
        let v = |n: i32| n * 3 / 2;
        assert_eq!(
            observe(&mut s, 0, 7),
            vec![
                ("ENRAGE_MOVE", 0),
                ("OFF_WITH_YOUR_HEAD_MOVE", 5 * v(off + 2)),
                ("EXECUTION_MOVE", v(execution + 2)),
                ("ENRAGE_MOVE", 0),
                ("OFF_WITH_YOUR_HEAD_MOVE", 5 * v(off + 4)),
                ("EXECUTION_MOVE", v(execution + 4)),
                ("ENRAGE_MOVE", 0)
            ]
        );
        assert_eq!(strength(&s, queen), 6);
        hit(&mut s, queen, 9999);
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn queen_finishes_her_opening_when_the_amalgam_dies_early() {
    for (asc, off, execution) in [(0, 3, 15), (10, 4, 18)] {
        let mut s = encounter("GL", EncounterId::QueenBoss, asc);
        let (amalgam, queen) = (enemy(&s, 0), enemy(&s, 1));
        hit(&mut s, amalgam, 9999);
        assert_eq!(next_move(&s, queen), "PUPPET_STRINGS_MOVE", "only Burn Bright is replaced");
        let v = |n: i32| n * 3 / 2;
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![
                ("PUPPET_STRINGS_MOVE", 0),
                ("YOU_ARE_MINE_MOVE", 0),
                ("OFF_WITH_YOUR_HEAD_MOVE", 5 * v(off)),
                ("EXECUTION_MOVE", v(execution)),
                ("ENRAGE_MOVE", 0),
                ("OFF_WITH_YOUR_HEAD_MOVE", 5 * v(off + 2))
            ]
        );
    }
}

#[test]
fn killing_the_queen_takes_her_minion_with_her() {
    let mut s = encounter("GL", EncounterId::QueenBoss, 0);
    let queen = enemy(&s, 1);
    hit(&mut s, queen, 9999);
    assert_eq!(s.context(), Context::CombatOver { victory: true });
}

#[test]
fn torch_head_amalgam_tackles_twice_then_beams() {
    for (asc, tackle, weak_tackle, max_hp) in [(0, 18, 14, 199), (10, 19, 15, 211)] {
        let mut s = tank("GL", asc);
        fight(&mut s, &[MonsterId::TorchHeadAmalgam, MonsterId::BigDummy]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(multi_attack(&s, en), None);
        assert_eq!(
            observe(&mut s, 0, 8),
            vec![
                ("TACKLE_MOVE", tackle),
                ("TACKLE_2_MOVE", tackle),
                ("BEAM_MOVE", 3 * 8),
                ("TACKLE_3_MOVE", weak_tackle),
                ("TACKLE_4_MOVE", weak_tackle),
                ("BEAM_MOVE", 3 * 8),
                ("TACKLE_3_MOVE", weak_tackle),
                ("TACKLE_4_MOVE", weak_tackle)
            ]
        );
    }
}

// ------------------------------------------------------------------ bosses: Test Subject

#[test]
fn test_subject_first_form_bites_and_bashes() {
    for (asc, bite, bash, enrage, max_hp) in [(0, 20, 14, 2, 100), (10, 22, 16, 3, 111)] {
        let mut s = encounter("GL", EncounterId::TestSubjectBoss, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::TestSubject]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::AdaptablePower), 1);
        assert_eq!(power(&s, en, PowerId::EnragePower), enrage);
        let mut log = Vec::new();
        for _ in 0..6 {
            let vulnerable = s.g.has_power(P, PowerId::VulnerablePower);
            let (mv, dmg) = observe(&mut s, 0, 1)[0];
            match mv {
                "BITE_MOVE" => assert_eq!(dmg, vs(vulnerable, bite)),
                "SKULL_BASH_MOVE" => {
                    assert_eq!(dmg, vs(vulnerable, bash));
                    assert_eq!(power(&s, P, PowerId::VulnerablePower), 1);
                }
                other => panic!("unexpected move {other}"),
            }
            log.push((mv, vulnerable));
        }
        // Vulnerable 1 from each Skull Bash lasts through the following Bite.
        assert_eq!(
            log,
            vec![("BITE_MOVE", false), ("SKULL_BASH_MOVE", false), ("BITE_MOVE", true), ("SKULL_BASH_MOVE", false), ("BITE_MOVE", true), ("SKULL_BASH_MOVE", false)]
        );
    }
}

#[test]
fn enrage_gives_strength_for_every_skill_played() {
    for (asc, enrage) in [(0, 2), (10, 3)] {
        let mut s = tank_with("GL", asc, &[(DEF, 0), (DEF, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0)]);
        fight(&mut s, &[MonsterId::TestSubject, MonsterId::BigDummy]);
        let (en, dummy) = (enemy(&s, 0), enemy(&s, 1));
        set_energy(&mut s, 5);
        play(&mut s, STRIKE, Some(dummy));
        assert_eq!(strength(&s, en), 0, "attacks do not enrage");
        play(&mut s, DEF, None);
        assert_eq!(strength(&s, en), enrage);
        play(&mut s, DEF, None);
        assert_eq!(strength(&s, en), 2 * enrage);
        play(&mut s, STRIKE, Some(dummy));
        assert_eq!(strength(&s, en), 2 * enrage);
    }
}

#[test]
fn test_subject_adapts_twice_before_it_dies() {
    for (asc, claw, lacerate, burns, growl_str, hp2, hp3) in [(0, 10, 10, 3, 2, 200, 300), (10, 11, 11, 5, 3, 212, 313)] {
        let mut s = encounter("GL", EncounterId::TestSubjectBoss, asc);
        let en = enemy(&s, 0);
        // Give it some Strength first: it is lost with the first death, like every other power but Adaptable.
        play(&mut s, DEF, None);
        assert!(strength(&s, en) > 0);

        // ---- first death
        hit(&mut s, en, 9999);
        assert!(s.in_combat(), "Adaptable stops the combat from ending");
        assert_eq!(monster_ids(&s), vec![MonsterId::TestSubject], "and keeps the body in the room");
        assert_eq!(hp(&s, en), 0);
        assert_eq!(next_move(&s, en), "RESPAWN_MOVE");
        assert!(matches!(monster::intents(&s.g, en)[..], [Intent::Heal, Intent::Buff]));
        assert!(!s.g.is_hittable(en), "not hittable while reviving");
        assert_eq!(power(&s, en, PowerId::AdaptablePower), 1);
        assert_eq!(power(&s, en, PowerId::EnragePower), 0);
        assert_eq!(strength(&s, en), 0);
        assert_eq!(observe(&mut s, 0, 1), vec![("RESPAWN_MOVE", 0)]);
        assert_eq!((hp(&s, en), s.g.creature(en).max_hp), (hp2, hp2));
        assert!(s.g.is_hittable(en));
        assert_eq!(power(&s, en, PowerId::PainfulStabsPower), 1);
        assert_eq!(power(&s, en, PowerId::AdaptablePower), 1);
        assert_eq!(s.g.monster(en).state[0], 1, "Respawns");
        // Multi Claw: one more hit every time; Painful Stabs: one Wound per unblocked hit.
        assert_eq!(multi_attack(&s, en), Some((claw, 3)));
        assert_eq!(observe(&mut s, 0, 1), vec![("MULTI_CLAW_MOVE", 3 * claw)]);
        assert_eq!(count(&s, PileType::Discard, CardId::Wound), 3);
        assert_eq!(multi_attack(&s, en), Some((claw, 4)));
        assert_eq!(observe(&mut s, 0, 2), vec![("MULTI_CLAW_MOVE", 4 * claw), ("MULTI_CLAW_MOVE", 5 * claw)]);
        assert_eq!(count_all(&s, CardId::Wound), 12);

        // ---- second death
        hit(&mut s, en, 9999);
        assert!(s.in_combat());
        assert_eq!(next_move(&s, en), "RESPAWN_MOVE");
        assert!(!s.g.is_hittable(en));
        assert_eq!(power(&s, en, PowerId::PainfulStabsPower), 1, "Painful Stabs survives its owner's death");
        assert_eq!(observe(&mut s, 0, 1), vec![("RESPAWN_MOVE", 0)]);
        assert_eq!((hp(&s, en), s.g.creature(en).max_hp), (hp3, hp3));
        assert_eq!(s.g.monster(en).state[0], 2);
        assert_eq!(power(&s, en, PowerId::NemesisPower), 1);
        assert_eq!(power(&s, en, PowerId::AdaptablePower), 0);
        assert_eq!(power(&s, en, PowerId::PainfulStabsPower), 0);
        // Nemesis: Intangible every other turn, starting with the turn it was gained.
        assert_eq!(power(&s, en, PowerId::IntangiblePower), 1);
        hit(&mut s, en, 50);
        assert_eq!(hp(&s, en), hp3 - 1);
        assert_eq!(status_intent(&s, en), None);
        assert_eq!(observe(&mut s, 0, 1), vec![("PHASE3_LACERATE_MOVE", 3 * lacerate)]);
        assert_eq!(count_all(&s, CardId::Wound), 12, "no more Wounds");
        assert_eq!(power(&s, en, PowerId::IntangiblePower), 0);
        hit(&mut s, en, 50);
        assert_eq!(hp(&s, en), hp3 - 51);
        assert_eq!(observe(&mut s, 0, 1), vec![("BIG_POUNCE", 45)]);
        assert_eq!(power(&s, en, PowerId::IntangiblePower), 1);
        assert_eq!(status_intent(&s, en), Some(burns));
        assert_eq!(observe(&mut s, 0, 1), vec![("BURNING_GROWL_MOVE", 0)]);
        assert_eq!(count_all(&s, CardId::Burn), burns as usize);
        assert_eq!(strength(&s, en), growl_str);
        assert_eq!(power(&s, en, PowerId::IntangiblePower), 0);
        assert_eq!(
            observe(&mut s, 0, 3),
            vec![("PHASE3_LACERATE_MOVE", 3 * (lacerate + growl_str)), ("BIG_POUNCE", 45 + growl_str), ("BURNING_GROWL_MOVE", 0)]
        );
        assert_eq!(strength(&s, en), 2 * growl_str);

        // ---- third death is final
        if power(&s, en, PowerId::IntangiblePower) > 0 {
            end_turns(&mut s, 1);
        }
        hit(&mut s, en, 9999);
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn nemesis_alternates_intangible_at_the_end_of_its_owners_turns() {
    let mut s = solo(MonsterId::BigDummy, 0);
    let en = enemy(&s, 0);
    apply_power(&mut s, en, PowerId::NemesisPower, 1);
    assert_eq!(power(&s, en, PowerId::IntangiblePower), 0);
    let mut seen = Vec::new();
    for _ in 0..6 {
        end_turns(&mut s, 1);
        seen.push(power(&s, en, PowerId::IntangiblePower));
    }
    assert_eq!(seen, vec![1, 0, 1, 0, 1, 0]);
}

#[test]
fn painful_stabs_adds_wounds_per_unblocked_hit_of_its_owners_attacks() {
    let mut s = solo(MonsterId::SingleAttackMoveMonster, 0);
    let en = enemy(&s, 0);
    apply_power(&mut s, en, PowerId::PainfulStabsPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(count(&s, PileType::Discard, CardId::Wound), 2, "Amount * unblocked hits");
    // A fully blocked attack adds nothing.
    s.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(999), ValueProp::UNPOWERED, None).map(|_| ()));
    let before = count_all(&s, CardId::Wound);
    s.with_cx(|cx| {
        use sts2::core::prelude::DamageCmd;
        DamageCmd::attack(Dec::from_i32(5)).with_hit_count(3).from_monster(en).execute(cx).map(|_| ())
    });
    assert_eq!(count_all(&s, CardId::Wound), before);
    // Three unblocked hits: 6 Wounds. The player's own attacks add none.
    s.with_cx(|cx| {
        use sts2::core::prelude::DamageCmd;
        CreatureCmd::lose_block(cx, P, Dec::from_i32(9999))?;
        DamageCmd::attack(Dec::from_i32(5)).with_hit_count(3).from_monster(en).execute(cx).map(|_| ())
    });
    assert_eq!(count_all(&s, CardId::Wound), before + 6);
    hit(&mut s, en, 1);
    assert_eq!(count_all(&s, CardId::Wound), before + 6);
    // The owner stays in the room when it dies, and keeps the power.
    let mut s = tank("GL", 0);
    fight(&mut s, &[MonsterId::TenHpMonster, MonsterId::BigDummy]);
    let en = enemy(&s, 0);
    apply_power(&mut s, en, PowerId::PainfulStabsPower, 1);
    apply_power(&mut s, en, PowerId::StrengthPower, 1);
    hit(&mut s, en, 99);
    assert!(s.g.is_dead(en));
    assert_eq!(monster_ids(&s), vec![MonsterId::TenHpMonster, MonsterId::BigDummy]);
    assert_eq!(power(&s, en, PowerId::PainfulStabsPower), 1);
    assert_eq!(strength(&s, en), 0);
}

// ------------------------------------------------------------------ bosses: Aeonglass

fn wither_damages(sim: &Sim) -> Vec<i32> {
    let cb = sim.g.combat();
    let mut v: Vec<(CardUid, i32)> = [&cb.pcs[0].hand, &cb.pcs[0].draw, &cb.pcs[0].discard, &cb.pcs[0].exhaust]
        .iter()
        .flat_map(|p| p.iter())
        .filter(|c| sim.g.card(**c).id == CardId::Wither)
        .map(|c| (*c, sim.g.card(*c).var(Var::Damage).trunc_i32()))
        .collect();
    v.sort_by_key(|(c, _)| c.0);
    v.into_iter().map(|(_, d)| d).collect()
}

#[test]
fn aeonglass_ebbs_lasers_and_intensifies() {
    for (asc, ebb, lasers, base_str, withers, max_hp) in [(0, 26, 11, 3, 1usize, 512), (10, 32, 12, 4, 2usize, 535)] {
        let mut s = encounter("GL", EncounterId::AeonglassBoss, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::Aeonglass]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::ArtifactPower), 3);
        let presences = s.g.get_power_instances(en, PowerId::WitheringPresencePower);
        assert_eq!(presences.len(), 1, "one per opponent");
        assert_eq!(s.g.power(presences[0]).amount, 6);
        assert_eq!(s.g.power(presences[0]).target, Some(P));
        assert_eq!(observe(&mut s, 0, 1), vec![("EBB_MOVE", ebb)]);
        assert_eq!(block(&s, en), 33);
        assert_eq!(observe(&mut s, 0, 1), vec![("EYE_LASERS_MOVE", 2 * lasers)]);
        assert_eq!(status_intent(&s, en), Some(withers as i32));
        assert_eq!(observe(&mut s, 0, 1), vec![("INCREASING_INTENSITY_MOVE", 0)]);
        // The new Withers are matched to the upgrade count (1): 3 + 3 damage.
        assert_eq!(count(&s, PileType::Discard, CardId::Wither), withers);
        assert_eq!(wither_damages(&s), vec![6; withers]);
        assert_eq!(strength(&s, en), base_str);
        assert_eq!(observe(&mut s, 0, 3), vec![("EBB_MOVE", ebb + base_str), ("EYE_LASERS_MOVE", 2 * (lasers + base_str)), ("INCREASING_INTENSITY_MOVE", 0)]);
        // Old Withers are upgraded again; new ones come out at the same level. Strength: base, then base + 1.
        assert_eq!(wither_damages(&s), vec![9; 2 * withers]);
        assert_eq!(strength(&s, en), 2 * base_str + 1);
        assert_eq!(observe(&mut s, 0, 3), vec![("EBB_MOVE", ebb + 2 * base_str + 1), ("EYE_LASERS_MOVE", 2 * (lasers + 2 * base_str + 1)), ("INCREASING_INTENSITY_MOVE", 0)]);
        assert_eq!(wither_damages(&s), vec![12; 3 * withers]);
        assert_eq!(strength(&s, en), 3 * base_str + 3);
    }
}

#[test]
fn withering_presence_adds_a_wither_every_sixth_card() {
    let mut s = tank_with("GL", 0, &[(DEF, 0); 20]);
    s.start_combat(SandboxCombat::Encounter(EncounterId::AeonglassBoss));
    let en = enemy(&s, 0);
    let presence = s.g.get_power(en, PowerId::WitheringPresencePower).unwrap();
    let display = |s: &Sim| power_b(PowerId::WitheringPresencePower).display_amount(&s.g, presence);
    assert_eq!(display(&s), 6);
    set_energy(&mut s, 20);
    for left in [5, 4, 3, 2, 1] {
        play(&mut s, DEF, None);
        assert_eq!(display(&s), left);
    }
    assert_eq!(count_all(&s, CardId::Wither), 0);
    // The count carries over to the next turns; the sixth card adds a Wither to the hand and resets it.
    end_turns(&mut s, 3);
    assert_eq!(display(&s), 1);
    assert_eq!(s.g.monster(en).state[1], 1, "WitherUpgradeCount after Increasing Intensity");
    let withers_before = wither_damages(&s).len();
    set_energy(&mut s, 20);
    play(&mut s, DEF, None);
    assert_eq!(display(&s), 6);
    assert_eq!(count(&s, PileType::Hand, CardId::Wither), 1);
    // The Aeonglass upgrades that Wither as well: 3 + 3 * 1.
    assert_eq!(wither_damages(&s), vec![6; withers_before + 1]);
    assert_eq!(s.g.power(presence).amount, 6, "the power's amount never changes");
    play(&mut s, DEF, None);
    assert_eq!(display(&s), 5);
}
