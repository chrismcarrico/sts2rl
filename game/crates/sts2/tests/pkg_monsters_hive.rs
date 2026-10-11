//! Package `monsters-hive`: the Hive act's monsters, their powers and encounters.
//! Expected numbers are taken from the C# embedded in each ported file.
//!
//! Damage is measured from the `Damage` log events whose dealer is a monster, so the tests stay
//! valid when status cards and powers owned by other packages (Toxic, Sandpit, ...) get ported.
mod common;
use common::*;
use sts2::core::monster;
use sts2::core::prelude::{CreatureCmd, Dec, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const STRIKE: CardId = CardId::StrikeIronclad;
const DEFEND: CardId = CardId::DefendIronclad;

// ------------------------------------------------------------------ helpers

/// An Ironclad with 9999 HP, no relics and the given deck.
fn mk(seed: &str, asc: u8, deck: &[(CardId, u8)]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, CharacterId::Ironclad);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(Vec::new());
    spec.ascension = asc;
    spec.hp = Some(9999);
    spec.max_hp = Some(9999);
    Sim::sandbox(&spec)
}

fn strikes(n: usize) -> Vec<(CardId, u8)> {
    vec![(STRIKE, 0); n]
}

/// A fight against explicit monsters (no encounter, so no slots).
fn vs(seed: &str, asc: u8, monsters: &[MonsterId]) -> Sim {
    let mut s = mk(seed, asc, &strikes(5));
    fight(&mut s, monsters);
    s.drain_events();
    s
}

/// A fight against an encounter.
fn enc(seed: &str, asc: u8, e: EncounterId) -> Sim {
    let mut s = mk(seed, asc, &strikes(5));
    s.start_combat(SandboxCombat::Encounter(e));
    s.drain_events();
    s
}

fn monsters(sim: &Sim) -> Vec<MonsterId> {
    sim.g.combat().enemies.iter().map(|c| sim.g.creature(*c).monster_id().unwrap()).collect()
}

fn move_id(sim: &Sim, c: CreatureId, idx: u8) -> &'static str {
    monster::graph_of(&sim.g, c).id(idx)
}

/// What the enemies did since the last drain: (creature, move id) in order, and the unblocked
/// damage each monster dealt to the player.
fn collect(sim: &mut Sim) -> (Vec<(CreatureId, &'static str)>, i32) {
    let mut moves = Vec::new();
    let mut dmg = 0;
    for e in sim.drain_events() {
        match e {
            LogEvent::MonsterMove { creature, move_idx } => moves.push((creature, move_id(sim, creature, move_idx))),
            LogEvent::Damage { target, unblocked, dealer: Some(d), .. } if target == P && d != P => dmg += unblocked,
            _ => {}
        }
    }
    (moves, dmg)
}

/// Ends the turn; returns the moves performed (ids, in order) and the damage monsters dealt.
fn turn(sim: &mut Sim) -> (Vec<&'static str>, i32) {
    sim.drain_events();
    sim.step(Action::EndTurn);
    let (m, d) = collect(sim);
    (m.into_iter().map(|x| x.1).collect(), d)
}

/// `n` turns of a single monster: (move, damage) per turn.
fn solo_turns(sim: &mut Sim, n: usize) -> Vec<(&'static str, i32)> {
    (0..n)
        .map(|_| {
            let (m, d) = turn(sim);
            assert_eq!(m.len(), 1, "one move per turn: {m:?}");
            (m[0], d)
        })
        .collect()
}

/// Picks the ascension-10 value or the base value (`GetValueIfAscension(level, asc, base)`).
fn av(asc: u8, at_asc: i32, base: i32) -> i32 {
    if asc >= 10 {
        at_asc
    } else {
        base
    }
}

fn hp_in(sim: &Sim, c: CreatureId, lo: i32, hi: i32) {
    let cr = sim.g.creature(c);
    assert!((lo..=hi).contains(&cr.max_hp), "max hp {} not in {lo}..={hi}", cr.max_hp);
    assert_eq!(cr.hp, cr.max_hp);
}

fn mstate(sim: &Sim, c: CreatureId, slot: usize) -> i32 {
    sim.g.monster(c).state[slot]
}

/// Deals `amount` attack damage from the player to `target` (a powered attack without a card).
fn hit(sim: &mut Sim, target: CreatureId, amount: i32) {
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, target, Dec::from_i32(amount), ValueProp::MOVE, Some(P), None).map(|_| ()));
}

fn give_block(sim: &mut Sim, c: CreatureId, amount: i32) {
    sim.g.creature_mut(c).block = amount;
}

fn energy(sim: &mut Sim, n: i32) {
    sim.g.combat_mut().energy = n;
}

fn count(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

const ASCS: [u8; 2] = [0, 10];

// ------------------------------------------------------------------ Bowlbugs

#[test]
fn bowlbug_egg_bites_and_blocks() {
    for asc in ASCS {
        let mut s = vs("EGG", asc, &[MonsterId::BowlbugEgg]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 23, 21), av(asc, 24, 22));
        let d = av(asc, 8, 7);
        for _ in 0..6 {
            assert_eq!(next_move(&s, e), "BITE_MOVE");
            assert!(monster::intends_to_attack(&s.g, e));
            assert_eq!(turn(&mut s), (vec!["BITE_MOVE"], d));
            // ProtectBlock, cleared at the start of the next enemy turn.
            assert_eq!(block(&s, e), av(asc, 8, 7));
        }
    }
}

#[test]
fn bowlbug_nectar_thrash_buff_thrash2() {
    for asc in ASCS {
        let mut s = vs("NECTAR", asc, &[MonsterId::BowlbugNectar]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 36, 35), av(asc, 39, 38));
        let st = av(asc, 16, 15);
        assert_eq!(
            solo_turns(&mut s, 6),
            vec![("THRASH_MOVE", 3), ("BUFF_MOVE", 0), ("THRASH2_MOVE", 3 + st), ("THRASH2_MOVE", 3 + st), ("THRASH2_MOVE", 3 + st), ("THRASH2_MOVE", 3 + st)]
        );
        assert_eq!(power(&s, e, PowerId::StrengthPower), st);
    }
}

#[test]
fn bowlbug_rock_headbutts() {
    for asc in ASCS {
        let mut s = vs("ROCK", asc, &[MonsterId::BowlbugRock]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 46, 45), av(asc, 49, 48));
        assert_eq!(power(&s, e, PowerId::ImbalancedPower), 1);
        let d = av(asc, 16, 15);
        assert_eq!(solo_turns(&mut s, 6), vec![("HEADBUTT_MOVE", d); 6]);
    }
}

#[test]
fn bowlbug_rock_is_stunned_when_fully_blocked() {
    for asc in ASCS {
        let mut s = vs("ROCK2", asc, &[MonsterId::BowlbugRock]);
        let e = enemy(&s, 0);
        let d = av(asc, 16, 15);
        // Fully blocked headbutt: Imbalanced sets IsOffBalance, the move then stuns itself.
        give_block(&mut s, P, 50);
        assert_eq!(turn(&mut s), (vec!["HEADBUTT_MOVE"], 0));
        assert_eq!(mstate(&s, e, 0), 1, "IsOffBalance");
        assert_eq!(next_move(&s, e), "STUNNED");
        assert!(monster::is_stunned(&s.g, e));
        assert!(!monster::intends_to_attack(&s.g, e));
        // The stun turn runs DizzyMove (IsOffBalance = false), then it headbutts again.
        assert_eq!(turn(&mut s), (vec!["STUNNED"], 0));
        assert_eq!(mstate(&s, e, 0), 0);
        assert_eq!(next_move(&s, e), "HEADBUTT_MOVE");
        // Partially blocked: no stun.
        give_block(&mut s, P, 5);
        assert_eq!(turn(&mut s), (vec!["HEADBUTT_MOVE"], d - 5));
        assert_eq!(mstate(&s, e, 0), 0);
        assert_eq!(turn(&mut s), (vec!["HEADBUTT_MOVE"], d));
    }
}

#[test]
fn imbalanced_stuns_other_monsters() {
    // On anything but a BowlbugRock the power stuns with the default (no-op) stun move.
    let mut s = vs("IMB", 0, &[MonsterId::SingleAttackMoveMonster]);
    let e = enemy(&s, 0);
    apply_power(&mut s, e, PowerId::ImbalancedPower, 1);
    let first = next_move(&s, e);
    give_block(&mut s, P, 50);
    let (m, d) = turn(&mut s);
    assert_eq!((m, d), (vec![first], 0));
    assert_eq!(next_move(&s, e), "STUNNED");
    assert_eq!(turn(&mut s), (vec!["STUNNED"], 0));
    // "If null, defaults to the last move they performed."
    assert_eq!(next_move(&s, e), first);
    // Unblocked damage does not trigger it.
    let (m, d) = turn(&mut s);
    assert_eq!(m, vec![first]);
    assert!(d > 0);
    assert_eq!(next_move(&s, e), first);
}

#[test]
fn bowlbug_silk_spit_then_thrash() {
    for asc in ASCS {
        let mut s = vs("SILK", asc, &[MonsterId::BowlbugSilk]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 41, 40), av(asc, 44, 43));
        let d = 2 * av(asc, 5, 4);
        assert_eq!(turn(&mut s), (vec!["TOXIC_SPIT_MOVE"], 0));
        assert_eq!(power(&s, P, PowerId::WeakPower), 1);
        assert_eq!(
            solo_turns(&mut s, 5),
            vec![("THRASH_MOVE", d), ("TOXIC_SPIT_MOVE", 0), ("THRASH_MOVE", d), ("TOXIC_SPIT_MOVE", 0), ("THRASH_MOVE", d)]
        );
    }
}

// ------------------------------------------------------------------ Chomper

#[test]
fn chompers_alternate_clamp_and_screech() {
    for asc in ASCS {
        let mut s = enc("CHOMP", asc, EncounterId::ChompersNormal);
        assert_eq!(monsters(&s), vec![MonsterId::Chomper, MonsterId::Chomper]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        for e in [a, b] {
            hp_in(&s, e, av(asc, 63, 60), av(asc, 67, 64));
            assert_eq!(power(&s, e, PowerId::ArtifactPower), 2);
        }
        assert_eq!(mstate(&s, a, 0), 0);
        assert_eq!(mstate(&s, b, 0), 1, "ScreamFirst");
        let d = 2 * av(asc, 9, 8);
        for t in 0..6 {
            let expect = if t % 2 == 0 { vec!["CLAMP_MOVE", "SCREECH_MOVE"] } else { vec!["SCREECH_MOVE", "CLAMP_MOVE"] };
            assert_eq!(turn(&mut s), (expect, d), "turn {t}");
        }
        // Six screeches of 3 Dazed each (Dazed is ethereal, so some are exhausted by now).
        let dazed: usize = [PileType::Hand, PileType::Draw, PileType::Discard, PileType::Exhaust].iter().map(|p| count(&s, *p, CardId::Dazed)).sum();
        assert_eq!(dazed, 18);
    }
}

#[test]
fn chomper_screech_adds_three_dazed_to_discard() {
    let mut s = mk("CHOMP2", 0, &strikes(10));
    s.start_combat(SandboxCombat::Encounter(EncounterId::ChompersNormal));
    turn(&mut s);
    // The hand was flushed before the enemy turn; the new hand was drawn from the draw pile.
    assert_eq!(count(&s, PileType::Discard, CardId::Dazed), 3);
    assert_eq!(count(&s, PileType::Draw, CardId::Dazed), 0);
}

// ------------------------------------------------------------------ Kaiser Crab

#[test]
fn crusher_cycle() {
    for asc in ASCS {
        let mut s = vs("CRUSH", asc, &[MonsterId::Crusher]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 219, 209), av(asc, 219, 209));
        assert_eq!(power(&s, e, PowerId::BackAttackLeftPower), 1);
        assert_eq!(power(&s, e, PowerId::CrabRagePower), 1);
        let st = av(asc, 3, 2);
        let thrash = av(asc, 14, 12);
        assert_eq!(turn(&mut s), (vec!["THRASH_MOVE"], thrash));
        assert_eq!(turn(&mut s), (vec!["ENLARGING_STRIKE_MOVE"], 4));
        assert_eq!(turn(&mut s), (vec!["BUG_STING_MOVE"], 2 * av(asc, 7, 6)));
        assert_eq!(power(&s, P, PowerId::WeakPower), 2);
        assert_eq!(power(&s, P, PowerId::FrailPower), 2);
        assert_eq!(turn(&mut s), (vec!["ADAPT_MOVE"], 0));
        assert_eq!(power(&s, e, PowerId::StrengthPower), st);
        assert_eq!(turn(&mut s), (vec!["GUARDED_STRIKE_MOVE"], av(asc, 14, 12) + st));
        assert_eq!(block(&s, e), 18);
        assert_eq!(turn(&mut s), (vec!["THRASH_MOVE"], thrash + st));
        assert_eq!(turn(&mut s), (vec!["ENLARGING_STRIKE_MOVE"], 4 + st));
    }
}

#[test]
fn rocket_cycle() {
    for asc in ASCS {
        let mut s = vs("ROCKET", asc, &[MonsterId::Rocket]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 209, 199), av(asc, 209, 199));
        assert_eq!(power(&s, e, PowerId::BackAttackRightPower), 1);
        assert_eq!(power(&s, e, PowerId::CrabRagePower), 1);
        assert_eq!(power(&s, P, PowerId::SurroundedPower), 1);
        let st = av(asc, 3, 2);
        // Facing right, a BackAttackRight dealer gets no bonus.
        assert_eq!(
            solo_turns(&mut s, 7),
            vec![
                ("TARGETING_RETICLE_MOVE", av(asc, 4, 3)),
                ("PRECISION_BEAM_MOVE", av(asc, 20, 18)),
                ("CHARGE_UP_MOVE", 0),
                ("LASER_MOVE", av(asc, 35, 31) + st),
                ("RECHARGE_MOVE", 0),
                ("TARGETING_RETICLE_MOVE", av(asc, 4, 3) + st),
                ("PRECISION_BEAM_MOVE", av(asc, 20, 18) + st),
            ]
        );
        assert_eq!(power(&s, e, PowerId::StrengthPower), st);
    }
}

fn facing(sim: &Sim) -> i32 {
    let p = sim.g.get_power(P, PowerId::SurroundedPower).expect("Surrounded");
    sim.g.power(p).data[0]
}

#[test]
fn kaiser_crab_surrounded_and_crab_rage() {
    for asc in ASCS {
        let mut s = mk("CRAB", asc, &strikes(5));
        s.start_combat(SandboxCombat::Encounter(EncounterId::KaiserCrabBoss));
        assert_eq!(monsters(&s), vec![MonsterId::Crusher, MonsterId::Rocket]);
        let (crusher, rocket) = (enemy(&s, 0), enemy(&s, 1));
        assert_eq!(facing(&s), 0, "faces right");
        // Facing right: the Crusher (BackAttackLeft) is behind the player and deals 1.5x.
        // Thrash 12/14 -> 18/21, Targeting Reticle 3/4.
        assert_eq!(turn(&mut s), (vec!["THRASH_MOVE", "TARGETING_RETICLE_MOVE"], av(asc, 21, 18) + av(asc, 4, 3)));
        // Targeting the Rocket while facing right changes nothing; targeting the Crusher turns the player around.
        play(&mut s, STRIKE, Some(rocket));
        assert_eq!(facing(&s), 0);
        play(&mut s, STRIKE, Some(crusher));
        assert_eq!(facing(&s), 1, "faces left");
        // Now the Rocket is behind: Enlarging Strike 4, Precision Beam 18/20 -> 27/30.
        assert_eq!(turn(&mut s), (vec!["ENLARGING_STRIKE_MOVE", "PRECISION_BEAM_MOVE"], 4 + av(asc, 30, 27)));
        // Targeting the Crusher again while facing left changes nothing.
        play(&mut s, STRIKE, Some(crusher));
        assert_eq!(facing(&s), 1);
        play(&mut s, STRIKE, Some(rocket));
        assert_eq!(facing(&s), 0);
        play(&mut s, STRIKE, Some(crusher));
        assert_eq!(facing(&s), 1);
        // The Crusher dies: every hittable enemy has BackAttackRight, so the player turns right;
        // the Rocket's Crab Rage gives 6 Strength and 99 Block and removes itself.
        s.with_cx(|cx| CreatureCmd::kill(cx, crusher, false));
        assert_eq!(monsters(&s), vec![MonsterId::Rocket]);
        assert_eq!(facing(&s), 0);
        assert_eq!(power(&s, rocket, PowerId::StrengthPower), 6);
        assert_eq!(block(&s, rocket), 99);
        assert_eq!(power(&s, rocket, PowerId::CrabRagePower), 0);
        // Charge Up next; then Laser with 6 + 2/3 Strength and no back-attack bonus.
        assert_eq!(turn(&mut s), (vec!["CHARGE_UP_MOVE"], 0));
        assert_eq!(turn(&mut s), (vec!["LASER_MOVE"], av(asc, 35, 31) + 6 + av(asc, 3, 2)));
    }
}

#[test]
fn surrounded_turns_on_targeted_potion() {
    sts2::init();
    let mut spec = SandboxSpec::new("CRABPOT", CharacterId::Ironclad);
    spec.deck = Some(strikes(5));
    spec.relics = Some(Vec::new());
    spec.potions = vec![PotionId::FirePotion];
    let mut s = Sim::sandbox(&spec);
    s.start_combat(SandboxCombat::Encounter(EncounterId::KaiserCrabBoss));
    let crusher = enemy(&s, 0);
    assert_eq!(facing(&s), 0);
    s.step(Action::UsePotion { slot: 0, target: Some(crusher) });
    assert_eq!(facing(&s), 1);
}

#[test]
fn surrounded_multiplies_only_back_attacks() {
    // 1.5x on a fractional base: 5 * 1.5 = 7.5 -> 7.
    let mut s = vs("SURR", 0, &[MonsterId::BigDummy, MonsterId::BigDummy]);
    let (l, r) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, P, PowerId::SurroundedPower, 1);
    apply_power(&mut s, l, PowerId::BackAttackLeftPower, 1);
    apply_power(&mut s, r, PowerId::BackAttackRightPower, 1);
    let dmg = |s: &mut Sim, dealer: CreatureId| {
        let before = player_hp(s);
        s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(5), ValueProp::MOVE, Some(dealer), None).map(|_| ()));
        before - player_hp(s)
    };
    assert_eq!(dmg(&mut s, l), 7);
    assert_eq!(dmg(&mut s, r), 5);
    // No dealer: no bonus.
    let before = player_hp(&s);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(5), ValueProp::MOVE, None, None).map(|_| ()));
    assert_eq!(before - player_hp(&s), 5);
    // Damage to someone else is untouched.
    let before = hp(&s, r);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, r, Dec::from_i32(5), ValueProp::MOVE, Some(l), None).map(|_| ()));
    assert_eq!(before - hp(&s, r), 5);
}

#[test]
fn crab_rage_ignores_the_other_side() {
    let mut s = vs("RAGE", 0, &[MonsterId::BigDummy, MonsterId::TenHpMonster]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, a, PowerId::CrabRagePower, 1);
    s.with_cx(|cx| CreatureCmd::kill(cx, b, false));
    assert_eq!(power(&s, a, PowerId::StrengthPower), 6);
    assert_eq!(block(&s, a), 99);
    assert!(!s.g.has_power(a, PowerId::CrabRagePower));
}

// ------------------------------------------------------------------ Decimillipede

const SEGMENTS: [MonsterId; 3] = [MonsterId::DecimillipedeSegmentFront, MonsterId::DecimillipedeSegmentMiddle, MonsterId::DecimillipedeSegmentBack];

/// The move a segment performs on turn `t` (0-based) given its `StarterMoveIdx`:
/// 0 = Writhe, 1 = Bulk, 2 = Constrict, then Writhe -> Constrict -> Bulk -> Writhe.
fn segment_move(starter: i32, t: usize) -> &'static str {
    const CYCLE: [&str; 3] = ["WRITHE_MOVE", "CONSTRICT_MOVE", "BULK_MOVE"];
    let start = match starter % 3 {
        0 => 0,
        1 => 2,
        _ => 1,
    };
    CYCLE[(start + t) % 3]
}

#[test]
fn decimillipede_segments_cycle() {
    for asc in ASCS {
        for seed in ["DECI1", "DECI2", "DECI3", "DECI4"] {
            let mut s = enc(seed, asc, EncounterId::DecimillipedeElite);
            assert_eq!(monsters(&s), SEGMENTS.to_vec());
            let segs: Vec<CreatureId> = s.g.combat().enemies.clone();
            let n = mstate(&s, segs[0], 0);
            assert!((0..3).contains(&n));
            assert_eq!(mstate(&s, segs[1], 0), (n + 1) % 3);
            assert_eq!(mstate(&s, segs[2], 0), (n + 2) % 3);
            // Even, pairwise distinct max HP inside [MinInitialHp, MaxInitialHp].
            let hps: Vec<i32> = segs.iter().map(|c| s.g.creature(*c).max_hp).collect();
            for (i, &c) in segs.iter().enumerate() {
                hp_in(&s, c, av(asc, 46, 40), av(asc, 52, 46));
                assert_eq!(hps[i] % 2, 0, "{hps:?}");
                assert_eq!(power(&s, c, PowerId::ReattachPower), 25);
            }
            assert!(hps[0] != hps[1] && hps[1] != hps[2] && hps[0] != hps[2], "{hps:?}");
            let (w, b, c) = (av(asc, 6, 5), av(asc, 7, 6), av(asc, 9, 8));
            let mut strength = [0; 3];
            for t in 0..7 {
                let mut expect_moves = Vec::new();
                let mut expect_dmg = 0;
                for i in 0..3 {
                    let m = segment_move(mstate(&s, segs[i], 0), t);
                    assert_eq!(next_move(&s, segs[i]), m);
                    expect_moves.push(m);
                    match m {
                        "WRITHE_MOVE" => expect_dmg += 2 * (w + strength[i]),
                        "BULK_MOVE" => {
                            expect_dmg += b + strength[i];
                            strength[i] += 2;
                        }
                        _ => expect_dmg += c + strength[i],
                    }
                }
                assert_eq!(turn(&mut s), (expect_moves, expect_dmg), "seed {seed} turn {t}");
                // Exactly one segment constricts each turn.
                assert_eq!(power(&s, P, PowerId::WeakPower), 1);
            }
            for i in 0..3 {
                assert_eq!(power(&s, segs[i], PowerId::StrengthPower), strength[i]);
            }
        }
    }
}

#[test]
fn decimillipede_hp_is_made_even_and_unique() {
    // Force a collision: all three start at the same odd max HP.
    let mut s = enc("DECIHP", 0, EncounterId::DecimillipedeElite);
    let segs: Vec<CreatureId> = s.g.combat().enemies.clone();
    for &c in &segs {
        s.g.creature_mut(c).max_hp = 45;
        s.g.creature_mut(c).hp = 45;
    }
    for &c in &segs {
        s.with_cx(|cx| sts2::core::registry::monster_b(cx.monster(c).id).after_added_to_room(cx, c));
    }
    // 45 -> 46; second: 46 taken -> 48 > 46 -> MinInitialHp 40; third: 46, 40 taken... 45 -> 46 -> 48 -> 40 -> 42.
    let hps: Vec<i32> = segs.iter().map(|c| s.g.creature(*c).max_hp).collect();
    assert_eq!(hps, vec![46, 40, 42]);
    for &c in &segs {
        assert_eq!(hp(&s, c), s.g.creature(c).max_hp);
    }
}

#[test]
fn decimillipede_segment_reattaches() {
    for asc in ASCS {
        let mut s = enc("DECIRE", asc, EncounterId::DecimillipedeElite);
        let segs: Vec<CreatureId> = s.g.combat().enemies.clone();
        let front = segs[0];
        hit(&mut s, front, 999);
        // Dead but still in the fight, not hittable, intending DEAD_MOVE.
        assert_eq!(hp(&s, front), 0);
        assert_eq!(monsters(&s), SEGMENTS.to_vec());
        assert!(!s.g.is_hittable(front));
        assert_eq!(next_move(&s, front), "DEAD_MOVE");
        assert!(s.in_combat());
        let (m, _) = turn(&mut s);
        assert_eq!(m[0], "DEAD_MOVE");
        assert_eq!(next_move(&s, front), "REATTACH_MOVE");
        assert_eq!(hp(&s, front), 0);
        let (m, _) = turn(&mut s);
        assert_eq!(m[0], "REATTACH_MOVE");
        assert_eq!(hp(&s, front), 25, "ReattachPower heals for its amount");
        assert!(s.g.is_hittable(front));
        // RAND: one of the three attacks.
        let nm = next_move(&s, front);
        assert!(["WRITHE_MOVE", "BULK_MOVE", "CONSTRICT_MOVE"].contains(&nm), "{nm}");
        let (m, d) = turn(&mut s);
        assert_eq!(m[0], nm);
        assert!(d > 0);
        // RAND cannot repeat the move it just made.
        assert_ne!(next_move(&s, front), nm);
        // Killing all three ends the combat.
        for &c in &segs {
            hit(&mut s, c, 999);
        }
        // `with_cx` runs no win check of its own.
        s.with_cx(|cx| sts2::core::combat::check_win_condition(cx).map(|_| ()));
        assert!(!s.in_combat());
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn decimillipede_rand_sequence_is_seeded() {
    // After a reattach the segment picks from RAND with CannotRepeat; fixed seed, fixed sequence.
    let run = |seed: &str| {
        let mut s = enc(seed, 0, EncounterId::DecimillipedeElite);
        let front = enemy(&s, 0);
        hit(&mut s, front, 999);
        let mut seq = Vec::new();
        for _ in 0..9 {
            let (m, _) = turn(&mut s);
            seq.push(m[0]);
        }
        seq
    };
    let a = run("DECISEQ");
    assert_eq!(a, run("DECISEQ"));
    assert_eq!(&a[..2], &["DEAD_MOVE", "REATTACH_MOVE"]);
    // WRITHE -> CONSTRICT -> BULK -> WRITHE follow-ups after the first random pick.
    let cycle = ["WRITHE_MOVE", "CONSTRICT_MOVE", "BULK_MOVE"];
    let start = cycle.iter().position(|m| *m == a[2]).expect("an attack");
    for (i, m) in a[2..].iter().enumerate() {
        assert_eq!(*m, cycle[(start + i) % 3]);
    }
    assert_eq!(a[2], "BULK_MOVE", "seed DECISEQ");
}

// ------------------------------------------------------------------ Entomancer

#[test]
fn entomancer_cycle() {
    for asc in ASCS {
        let mut s = enc("ENTO", asc, EncounterId::EntomancerElite);
        assert_eq!(monsters(&s), vec![MonsterId::Entomancer]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 155, 145), av(asc, 155, 145));
        assert_eq!(power(&s, e, PowerId::PersonalHivePower), 1);
        let (hits, spear) = (av(asc, 8, 7), av(asc, 20, 18));
        assert_eq!(
            solo_turns(&mut s, 10),
            vec![
                ("BEES_MOVE", hits * 3),
                ("SPEAR_MOVE", spear),
                ("PHEROMONE_SPIT_MOVE", 0),
                ("BEES_MOVE", hits * 4),
                ("SPEAR_MOVE", spear + 1),
                ("PHEROMONE_SPIT_MOVE", 0),
                ("BEES_MOVE", hits * 5),
                ("SPEAR_MOVE", spear + 2),
                // Personal Hive is at 3: Strength +2 instead.
                ("PHEROMONE_SPIT_MOVE", 0),
                ("BEES_MOVE", hits * 7),
            ]
        );
        assert_eq!(power(&s, e, PowerId::PersonalHivePower), 3);
        assert_eq!(power(&s, e, PowerId::StrengthPower), 4);
    }
}

#[test]
fn personal_hive_adds_dazed_to_draw_pile() {
    let mut s = mk("HIVE", 0, &strikes(10));
    fight(&mut s, &[MonsterId::Entomancer]);
    let e = enemy(&s, 0);
    assert_eq!(count(&s, PileType::Draw, CardId::Dazed), 0);
    play(&mut s, STRIKE, Some(e));
    assert_eq!(count(&s, PileType::Draw, CardId::Dazed), 1);
    apply_power(&mut s, e, PowerId::PersonalHivePower, 2);
    play(&mut s, STRIKE, Some(e));
    assert_eq!(count(&s, PileType::Draw, CardId::Dazed), 4);
    assert_eq!(s.g.combat().draw.len(), 9);
    // Not a powered attack: nothing.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(3), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert_eq!(count(&s, PileType::Draw, CardId::Dazed), 4);
    // No dealer: nothing.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(3), ValueProp::MOVE, None, None).map(|_| ()));
    assert_eq!(count(&s, PileType::Draw, CardId::Dazed), 4);
}

// ------------------------------------------------------------------ Exoskeleton

/// Checks the Exoskeleton rules on a per-monster move list and returns the damage it implies.
fn exo_check(asc: u8, slot: usize, moves: &[&'static str]) -> Vec<i32> {
    let first = ["SKITTER_MOVE", "MANDIBLES_MOVE", "ENRAGE_MOVE"];
    if slot < 3 {
        assert_eq!(moves[0], first[slot]);
    } else {
        assert!(moves[0] == "SKITTER_MOVE" || moves[0] == "MANDIBLES_MOVE");
    }
    let mut strength = 0;
    let mut out = Vec::new();
    for (i, m) in moves.iter().enumerate() {
        if i > 0 {
            match moves[i - 1] {
                // RAND with CannotRepeat on both branches.
                "SKITTER_MOVE" => assert_eq!(*m, "MANDIBLES_MOVE"),
                "MANDIBLES_MOVE" => assert_eq!(*m, "ENRAGE_MOVE"),
                _ => assert!(*m == "SKITTER_MOVE" || *m == "MANDIBLES_MOVE"),
            }
        }
        out.push(match *m {
            "SKITTER_MOVE" => av(asc, 4, 3) * (1 + strength),
            "MANDIBLES_MOVE" => av(asc, 9, 8) + strength,
            _ => {
                strength += 2;
                0
            }
        });
    }
    out
}

fn exo_run(seed: &str, asc: u8, e: EncounterId, n: usize, turns: usize) -> Vec<Vec<&'static str>> {
    let mut s = enc(seed, asc, e);
    assert_eq!(monsters(&s), vec![MonsterId::Exoskeleton; n]);
    for i in 0..n {
        let c = enemy(&s, i);
        hp_in(&s, c, av(asc, 25, 24), av(asc, 29, 28));
        assert_eq!(power(&s, c, PowerId::HardToKillPower), 9);
    }
    let mut per: Vec<Vec<&'static str>> = vec![Vec::new(); n];
    let mut dmg = Vec::new();
    for _ in 0..turns {
        let (m, d) = turn(&mut s);
        assert_eq!(m.len(), n);
        for i in 0..n {
            per[i].push(m[i]);
        }
        dmg.push(d);
    }
    let implied: Vec<Vec<i32>> = (0..n).map(|i| exo_check(asc, i, &per[i])).collect();
    for t in 0..turns {
        assert_eq!(dmg[t], implied.iter().map(|v| v[t]).sum::<i32>(), "turn {t}");
    }
    per
}

#[test]
fn exoskeletons_normal_moves() {
    for asc in ASCS {
        let a = exo_run("EXO", asc, EncounterId::ExoskeletonsNormal, 4, 8);
        assert_eq!(a, exo_run("EXO", asc, EncounterId::ExoskeletonsNormal, 4, 8), "deterministic");
        // Seed EXO: the fourth slot starts from RAND; the RNG stream does not depend on ascension.
        let (s, m, e) = ("SKITTER_MOVE", "MANDIBLES_MOVE", "ENRAGE_MOVE");
        assert_eq!(a[0], vec![s, m, e, s, m, e, m, e]);
        assert_eq!(a[1], vec![m, e, m, e, m, e, m, e]);
        assert_eq!(a[2], vec![e, s, m, e, m, e, s, m]);
        assert_eq!(a[3], vec![m, e, s, m, e, s, m, e]);
    }
}

#[test]
fn exoskeletons_weak_moves() {
    for asc in ASCS {
        let a = exo_run("EXOW", asc, EncounterId::ExoskeletonsWeak, 3, 8);
        let (s, m, e) = ("SKITTER_MOVE", "MANDIBLES_MOVE", "ENRAGE_MOVE");
        assert_eq!(a[0], vec![s, m, e, s, m, e, s, m]);
        assert_eq!(a[1], vec![m, e, s, m, e, m, e, m]);
        assert_eq!(a[2], vec![e, m, e, m, e, s, m, e]);
    }
}

#[test]
fn hard_to_kill_caps_each_hit() {
    let mut s = vs("HTK", 0, &[MonsterId::BigDummy]);
    let e = enemy(&s, 0);
    apply_power(&mut s, e, PowerId::HardToKillPower, 9);
    let h = hp(&s, e);
    hit(&mut s, e, 50);
    assert_eq!(hp(&s, e), h - 9);
    hit(&mut s, e, 5);
    assert_eq!(hp(&s, e), h - 14);
    // The cap applies to unpowered damage too, and never to other creatures.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(30), ValueProp::UNPOWERED, None, None).map(|_| ()));
    assert_eq!(hp(&s, e), h - 23);
    let before = player_hp(&s);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(30), ValueProp::MOVE, Some(e), None).map(|_| ()));
    assert_eq!(player_hp(&s), before - 30);
}

// ------------------------------------------------------------------ Hunter Killer

fn hunter_run(seed: &str, asc: u8) -> Vec<&'static str> {
    let mut s = enc(seed, asc, EncounterId::HunterKillerNormal);
    assert_eq!(monsters(&s), vec![MonsterId::HunterKiller]);
    let e = enemy(&s, 0);
    hp_in(&s, e, av(asc, 126, 121), av(asc, 126, 121));
    assert_eq!(turn(&mut s), (vec!["TENDERIZING_GOOP_MOVE"], 0));
    assert_eq!(power(&s, P, PowerId::TenderPower), 1);
    let mut seq = vec!["TENDERIZING_GOOP_MOVE"];
    for _ in 0..12 {
        let (m, d) = turn(&mut s);
        match m[0] {
            "BITE_MOVE" => assert_eq!(d, av(asc, 19, 17)),
            "PUNCTURE_MOVE" => assert_eq!(d, 3 * av(asc, 8, 7)),
            x => panic!("unexpected move {x}"),
        }
        seq.push(m[0]);
    }
    for w in seq.windows(2) {
        assert!(!(w[0] == "BITE_MOVE" && w[1] == "BITE_MOVE"), "Bite cannot repeat: {seq:?}");
    }
    for w in seq.windows(3) {
        assert!(!w.iter().all(|m| *m == "PUNCTURE_MOVE"), "Puncture repeats at most twice: {seq:?}");
    }
    seq
}

#[test]
fn hunter_killer_moves() {
    for asc in ASCS {
        let a = hunter_run("HUNT", asc);
        assert_eq!(a, hunter_run("HUNT", asc));
        let (g, b, p) = ("TENDERIZING_GOOP_MOVE", "BITE_MOVE", "PUNCTURE_MOVE");
        assert_eq!(a, vec![g, p, p, b, p, p, b, p, b, p, b, p, p]);
        assert_eq!(hunter_run("HUNT2", asc), vec![g, b, p, b, p, p, b, p, b, p, b, p, p]);
    }
}

#[test]
fn tender_drains_and_restores() {
    let mut s = mk("TENDER", 0, &strikes(10));
    fight(&mut s, &[MonsterId::BigDummy]);
    let e = enemy(&s, 0);
    apply_power(&mut s, P, PowerId::TenderPower, 1);
    let tender = s.g.get_power(P, PowerId::TenderPower).unwrap();
    let h = hp(&s, e);
    play(&mut s, STRIKE, Some(e));
    assert_eq!(hp(&s, e), h - 6, "the first card is played at full strength");
    assert_eq!(power(&s, P, PowerId::StrengthPower), -1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), -1);
    assert_eq!(sts2::core::registry::power_b(PowerId::TenderPower).display_amount(&s.g, tender), 1);
    play(&mut s, STRIKE, Some(e));
    assert_eq!(hp(&s, e), h - 6 - 5);
    play(&mut s, STRIKE, Some(e));
    assert_eq!(hp(&s, e), h - 6 - 5 - 4);
    assert_eq!(power(&s, P, PowerId::StrengthPower), -3);
    assert_eq!(power(&s, P, PowerId::DexterityPower), -3);
    assert_eq!(sts2::core::registry::power_b(PowerId::TenderPower).display_amount(&s.g, tender), 3);
    // Restored at the end of the player's turn.
    s.step(Action::EndTurn);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 0);
    assert_eq!(sts2::core::registry::power_b(PowerId::TenderPower).display_amount(&s.g, tender), 0);
    assert_eq!(power(&s, P, PowerId::TenderPower), 1);
}

// ------------------------------------------------------------------ Infested Prism

#[test]
fn infested_prism_cycle() {
    for asc in ASCS {
        let mut s = enc("PRISM", asc, EncounterId::InfestedPrismsElite);
        assert_eq!(monsters(&s), vec![MonsterId::InfestedPrism]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 171, 161), av(asc, 171, 161));
        let spark = av(asc, 3, 2);
        assert_eq!(power(&s, e, PowerId::VitalSparkPower), spark);
        assert_eq!(turn(&mut s), (vec!["JAB_MOVE"], av(asc, 17, 15)));
        assert_eq!(turn(&mut s), (vec!["RADIATE_MOVE"], av(asc, 13, 11)));
        assert_eq!(block(&s, e), av(asc, 13, 11));
        assert_eq!(turn(&mut s), (vec!["WHIRLWIND_MOVE"], 3 * av(asc, 6, 5)));
        assert_eq!(block(&s, e), 0);
        assert_eq!(turn(&mut s), (vec!["PULSATE_MOVE"], av(asc, 10, 8)));
        assert_eq!(block(&s, e), av(asc, 22, 20));
        assert_eq!(power(&s, e, PowerId::VitalSparkPower), 2 * spark);
        assert_eq!(turn(&mut s), (vec!["JAB_MOVE"], av(asc, 17, 15)));
        assert_eq!(turn(&mut s), (vec!["RADIATE_MOVE"], av(asc, 13, 11)));
        assert_eq!(turn(&mut s), (vec!["WHIRLWIND_MOVE"], 3 * av(asc, 6, 5)));
        assert_eq!(turn(&mut s), (vec!["PULSATE_MOVE"], av(asc, 10, 8)));
        assert_eq!(power(&s, e, PowerId::VitalSparkPower), 3 * spark);
    }
}

fn tainted(sim: &Sim, c: CardUid) -> Option<i32> {
    sim.g.card(c).afflict.as_ref().filter(|a| a.id == AfflictionId::Tainted).map(|a| a.amount)
}

fn all_combat_cards(sim: &Sim) -> Vec<CardUid> {
    let c = sim.g.combat();
    c.hand.iter().chain(c.draw.iter()).chain(c.discard.iter()).chain(c.exhaust.iter()).copied().collect()
}

#[test]
fn vital_spark_taints_skills() {
    for asc in ASCS {
        let spark = av(asc, 3, 2);
        let deck = [(STRIKE, 0), (STRIKE, 0), (DEFEND, 0), (DEFEND, 0), (DEFEND, 0), (DEFEND, 0), (STRIKE, 0), (DEFEND, 0)];
        let mut s = mk("SPARK", asc, &deck);
        fight(&mut s, &[MonsterId::InfestedPrism]);
        let e = enemy(&s, 0);
        // BeforeCombatStart: every Skill is Tainted for the power's amount, nothing else is.
        for c in all_combat_cards(&s) {
            let expect = if s.g.card(c).id == DEFEND { Some(spark) } else { None };
            assert_eq!(tainted(&s, c), expect);
        }
        // Playing a Tainted card applies TaintedPower to the player; an Attack does not.
        energy(&mut s, 10);
        if hand_ids(&s).contains(&STRIKE) {
            play(&mut s, STRIKE, Some(e));
            assert_eq!(power(&s, P, PowerId::TaintedPower), 0);
        }
        play(&mut s, DEFEND, None);
        assert_eq!(power(&s, P, PowerId::TaintedPower), spark);
        // A Skill entering combat later is Tainted too; an Attack is not.
        let (new_skill, new_attack) = s.with_cx(|cx| {
            let a = sts2::core::combat::create_card(cx.g, DEFEND);
            sts2::core::cmd::card_pile::add_generated_card_to_combat(cx, a, PileType::Hand, true, CardPilePosition::Bottom)?;
            let b = sts2::core::combat::create_card(cx.g, STRIKE);
            sts2::core::cmd::card_pile::add_generated_card_to_combat(cx, b, PileType::Hand, true, CardPilePosition::Bottom)?;
            Ok((a, b))
        });
        assert_eq!(tainted(&s, new_skill), Some(spark));
        assert_eq!(tainted(&s, new_attack), None);
        // When the power's amount changes every Tainted card follows.
        apply_power(&mut s, e, PowerId::VitalSparkPower, 4);
        for c in all_combat_cards(&s) {
            if s.g.card(c).id == DEFEND {
                assert_eq!(tainted(&s, c), Some(spark + 4));
            }
        }
        // Removing the power (owner still in combat) clears the afflictions.
        s.with_cx(|cx| PowerCmd::remove_by_id(cx, e, PowerId::VitalSparkPower));
        for c in all_combat_cards(&s) {
            assert_eq!(tainted(&s, c), None);
        }
    }
}

// ------------------------------------------------------------------ Knowledge Demon

/// Ends the turn expecting a Curse of Knowledge choice; returns the option ids and the
/// Disintegration option's damage, then picks `pick`.
fn curse_turn(sim: &mut Sim, pick: CardId) -> (Vec<CardId>, i32) {
    sim.drain_events();
    sim.step(Action::EndTurn);
    let (req, _) = sim.pending_choice().expect("a Curse of Knowledge choice");
    assert_eq!(req.kind, SelectKind::ChooseACard);
    let ids: Vec<CardId> = req.cards.iter().map(|c| sim.g.card(*c).id).collect();
    let dis = req.cards.iter().find(|c| sim.g.card(**c).id == CardId::Disintegration).expect("Disintegration");
    let dmg = sim.g.card(*dis).var_int(Var::DisintegrationPower);
    pick_card(sim, pick);
    assert!(sim.pending_choice().is_none());
    (ids, dmg)
}

#[test]
fn knowledge_demon_cycle() {
    for asc in ASCS {
        let mut s = enc("DEMON", asc, EncounterId::KnowledgeDemonBoss);
        assert_eq!(monsters(&s), vec![MonsterId::KnowledgeDemon]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 399, 379), av(asc, 399, 379));
        let (slap, over, ponder, st) = (av(asc, 18, 17), av(asc, 9, 8), av(asc, 13, 11), av(asc, 3, 2));
        let sets = [(CardId::MindRot, PowerId::MindRotPower, 1), (CardId::Sloth, PowerId::SlothPower, 3), (CardId::WasteAway, PowerId::WasteAwayPower, 1)];
        hit(&mut s, e, 100);
        let hp0 = hp(&s, e);
        for (round, (card, pw, amount)) in sets.into_iter().enumerate() {
            let r = round as i32;
            assert_eq!(next_move(&s, e), "CURSE_OF_KNOWLEDGE_MOVE");
            assert!(!monster::intends_to_attack(&s.g, e));
            let (ids, dmg) = curse_turn(&mut s, card);
            assert_eq!(ids, vec![CardId::Disintegration, card]);
            assert_eq!(dmg, 6 + r, "_disintegrationDamageValues");
            assert_eq!(power(&s, P, pw), amount);
            assert_eq!(power(&s, P, PowerId::DisintegrationPower), 0);
            assert_eq!(mstate(&s, e, 0), r + 1, "CurseOfKnowledgeCounter");
            assert_eq!(turn(&mut s), (vec!["SLAP_MOVE"], slap + r * st));
            assert_eq!(turn(&mut s), (vec!["KNOWLEDGE_OVERWHELMING_MOVE"], 3 * (over + r * st)));
            assert_eq!(mstate(&s, e, 1), 1, "IsBurnt");
            assert_eq!(turn(&mut s), (vec!["PONDER_MOVE"], ponder + r * st));
            assert_eq!(mstate(&s, e, 1), 0);
            assert_eq!(power(&s, e, PowerId::StrengthPower), (r + 1) * st);
            // Ponder heals 30 per player.
            assert_eq!(hp(&s, e), hp0 + 30 * (r + 1));
        }
        // After three curses the branch goes to Slap instead.
        assert_eq!(turn(&mut s), (vec!["SLAP_MOVE"], slap + 3 * st));
        assert_eq!(turn(&mut s), (vec!["KNOWLEDGE_OVERWHELMING_MOVE"], 3 * (over + 3 * st)));
        assert_eq!(turn(&mut s), (vec!["PONDER_MOVE"], ponder + 3 * st));
        assert_eq!(turn(&mut s), (vec!["SLAP_MOVE"], slap + 4 * st));
        assert_eq!(mstate(&s, e, 0), 3);
    }
}

#[test]
fn knowledge_demon_disintegration_choice() {
    let mut s = enc("DEMON2", 0, EncounterId::KnowledgeDemonBoss);
    let (_, dmg) = curse_turn(&mut s, CardId::Disintegration);
    assert_eq!(dmg, 6);
    assert_eq!(power(&s, P, PowerId::DisintegrationPower), 6);
    assert_eq!(power(&s, P, PowerId::MindRotPower), 0);
    // The offered cards never enter a pile.
    for p in [PileType::Hand, PileType::Draw, PileType::Discard, PileType::Exhaust] {
        assert_eq!(count(&s, p, CardId::Disintegration) + count(&s, p, CardId::MindRot), 0);
    }
}

// ------------------------------------------------------------------ Louse Progenitor

#[test]
fn louse_progenitor_cycle() {
    for asc in ASCS {
        let mut s = enc("LOUSE", asc, EncounterId::LouseProgenitorNormal);
        assert_eq!(monsters(&s), vec![MonsterId::LouseProgenitor]);
        let e = enemy(&s, 0);
        hp_in(&s, e, av(asc, 138, 134), av(asc, 141, 136));
        let curl = av(asc, 18, 14);
        assert_eq!(power(&s, e, PowerId::CurlUpPower), curl);
        let (web, pounce) = (av(asc, 10, 9), av(asc, 16, 14));
        assert_eq!(turn(&mut s), (vec!["WEB_CANNON_MOVE"], web));
        assert_eq!(power(&s, P, PowerId::FrailPower), 2);
        assert_eq!(turn(&mut s), (vec!["CURL_AND_GROW_MOVE"], 0));
        assert_eq!(block(&s, e), curl);
        assert_eq!(mstate(&s, e, 0), 1, "Curled");
        assert_eq!(power(&s, e, PowerId::StrengthPower), 5);
        assert_eq!(turn(&mut s), (vec!["POUNCE_MOVE"], pounce + 5));
        assert_eq!(mstate(&s, e, 0), 0);
        assert_eq!(turn(&mut s), (vec!["WEB_CANNON_MOVE"], web + 5));
        assert_eq!(turn(&mut s), (vec!["CURL_AND_GROW_MOVE"], 0));
        assert_eq!(turn(&mut s), (vec!["POUNCE_MOVE"], pounce + 10));
        assert_eq!(turn(&mut s), (vec!["WEB_CANNON_MOVE"], web + 10));
    }
}

#[test]
fn curl_up_blocks_after_the_attacking_card() {
    for asc in ASCS {
        let mut s = enc("CURL", asc, EncounterId::LouseProgenitorNormal);
        let e = enemy(&s, 0);
        let curl = av(asc, 18, 14);
        // Damage without a card source does nothing.
        hit(&mut s, e, 3);
        assert_eq!(block(&s, e), 0);
        assert_eq!(power(&s, e, PowerId::CurlUpPower), curl);
        let h = hp(&s, e);
        play(&mut s, STRIKE, Some(e));
        // The Strike lands in full, then the louse curls up and the power is gone.
        assert_eq!(hp(&s, e), h - 6);
        assert_eq!(block(&s, e), curl);
        assert_eq!(power(&s, e, PowerId::CurlUpPower), 0);
        assert_eq!(mstate(&s, e, 0), 1, "Curled");
        play(&mut s, STRIKE, Some(e));
        assert_eq!(block(&s, e), curl - 6);
        // Web Cannon uncurls.
        turn(&mut s);
        assert_eq!(mstate(&s, e, 0), 0);
    }
}

#[test]
fn curl_up_on_another_monster() {
    let mut s = vs("CURL2", 0, &[MonsterId::BigDummy]);
    let e = enemy(&s, 0);
    apply_power(&mut s, e, PowerId::CurlUpPower, 7);
    play(&mut s, STRIKE, Some(e));
    assert_eq!(block(&s, e), 7);
    assert_eq!(mstate(&s, e, 0), 0, "only a LouseProgenitor is marked Curled");
    assert!(!s.g.has_power(e, PowerId::CurlUpPower));
}

// ------------------------------------------------------------------ Mytes

#[test]
fn mytes_cycle() {
    for asc in ASCS {
        let mut s = enc("MYTE", asc, EncounterId::MytesNormal);
        assert_eq!(monsters(&s), vec![MonsterId::Myte, MonsterId::Myte]);
        for i in 0..2 {
            hp_in(&s, enemy(&s, i), av(asc, 64, 61), av(asc, 69, 67));
        }
        assert_ne!(s.g.creature(enemy(&s, 0)).max_hp, s.g.creature(enemy(&s, 1)).max_hp);
        let (bite, suck, st) = (av(asc, 15, 13), av(asc, 6, 4), av(asc, 3, 2));
        // first: Toxic, Bite, Suck, ...; second: Suck, Toxic, Bite, ...
        assert_eq!(turn(&mut s), (vec!["TOXIC_MOVE", "SUCK_MOVE"], suck));
        assert_eq!(count(&s, PileType::Hand, CardId::Toxic), 2, "two Toxic into the hand");
        assert_eq!(turn(&mut s), (vec!["BITE_MOVE", "TOXIC_MOVE"], bite));
        assert_eq!(turn(&mut s), (vec!["SUCK_MOVE", "BITE_MOVE"], suck + bite + st));
        assert_eq!(turn(&mut s), (vec!["TOXIC_MOVE", "SUCK_MOVE"], suck + st));
        assert_eq!(turn(&mut s), (vec!["BITE_MOVE", "TOXIC_MOVE"], bite + st));
        assert_eq!(turn(&mut s), (vec!["SUCK_MOVE", "BITE_MOVE"], suck + st + bite + 2 * st));
        assert_eq!(power(&s, enemy(&s, 0), PowerId::StrengthPower), 2 * st);
        assert_eq!(power(&s, enemy(&s, 1), PowerId::StrengthPower), 2 * st);
    }
}
