//! Package `monsters-underdocks`: the monsters, monster powers and encounters of the Underdocks act.
//! Expected numbers are taken from the C# embedded in each ported file.
//!
//! Several powers these monsters apply (Ritual, Vigor, Plating, Thorns, ...) belong to other
//! packages. The tests read the attacker's Strength (and Vigor, if ported) before each move instead
//! of hard-coding what those powers do, so they hold whether or not those powers are ported.
mod common;
use common::*;
use sts2::core::combat::CombatSetup;
use sts2::core::prelude::{combat, CreatureCmd, Dec, Spawn};
use sts2::core::registry::{encounter_b, power_b};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

fn defends() -> Vec<(CardId, u8)> {
    vec![(DEF, 0); 5]
}

/// Makes the player durable enough to watch many monster turns.
fn tough(sim: &mut Sim) {
    let p = sim.g.creature_mut(P);
    p.hp = 9999;
    p.max_hp = 9999;
}

fn new_sim(seed: &str, asc: u8, deck: &[(CardId, u8)]) -> Sim {
    game_asc(seed, CharacterId::Ironclad, deck, &[], asc)
}

/// A sandbox fight against `monsters` with five Defends (never played) and a 9999 HP player.
fn start(seed: &str, asc: u8, monsters: &[MonsterId]) -> Sim {
    let mut s = new_sim(seed, asc, &defends());
    fight(&mut s, monsters);
    tough(&mut s);
    s
}

/// Like `start`, with instance fields set the way an encounter would set them.
fn start_spawns(seed: &str, asc: u8, spawns: Vec<Spawn>) -> Sim {
    let mut s = new_sim(seed, asc, &defends());
    s.with_cx(|cx| combat::start_combat(cx, CombatSetup::Monsters(spawns)));
    tough(&mut s);
    s
}

fn start_enc(seed: &str, asc: u8, enc: EncounterId) -> Sim {
    let mut s = new_sim(seed, asc, &defends());
    s.start_combat(SandboxCombat::Encounter(enc));
    tough(&mut s);
    s
}

fn enemies(sim: &Sim) -> Vec<CreatureId> {
    sim.g.combat().enemies.clone()
}

fn monster_ids(sim: &Sim) -> Vec<MonsterId> {
    enemies(sim).iter().map(|c| sim.g.creature(*c).monster_id().unwrap()).collect()
}

fn max_hp(sim: &Sim, c: CreatureId) -> i32 {
    sim.g.creature(c).max_hp
}

fn mstate(sim: &Sim, c: CreatureId, i: usize) -> i32 {
    sim.g.monster(c).state[i]
}

fn strength(sim: &Sim, c: CreatureId) -> i32 {
    power(sim, c, PowerId::StrengthPower)
}

/// Damage (blocked + unblocked) of every hit `dealer` landed on the player in `events`.
fn hits_by(events: &[LogEvent], dealer: CreatureId) -> Vec<i32> {
    events
        .iter()
        .filter_map(|ev| match ev {
            LogEvent::Damage { target, blocked, unblocked, dealer: d, .. } if *target == P && *d == Some(dealer) => Some(blocked + unblocked),
            _ => None,
        })
        .collect()
}

/// Ends the turn; returns the move `e` had announced and the hits it landed on the player.
fn turn(sim: &mut Sim, e: CreatureId) -> (&'static str, Vec<i32>) {
    let mv = next_move(sim, e);
    sim.drain_events();
    sim.step(Action::EndTurn);
    let ev = sim.drain_events();
    (mv, hits_by(&ev, e))
}

/// `n` turns of a single enemy.
fn seq(sim: &mut Sim, e: CreatureId, n: usize) -> Vec<(&'static str, Vec<i32>)> {
    (0..n).map(|_| turn(sim, e)).collect()
}

/// Ends the turn; for every enemy present before the turn: its announced move and its hits.
fn turn_all(sim: &mut Sim) -> Vec<(CreatureId, &'static str, Vec<i32>)> {
    let es = enemies(sim);
    let mvs: Vec<&'static str> = es.iter().map(|e| next_move(sim, *e)).collect();
    sim.drain_events();
    sim.step(Action::EndTurn);
    let ev = sim.drain_events();
    es.iter().zip(mvs).map(|(e, m)| (*e, m, hits_by(&ev, *e))).collect()
}

fn moves_of(t: &[(CreatureId, &'static str, Vec<i32>)]) -> Vec<&'static str> {
    t.iter().map(|x| x.1).collect()
}

/// Unblockable, unpowered damage from nobody.
fn hurt(sim: &mut Sim, c: CreatureId, n: i32) {
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, c, Dec::from_i32(n), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None).map(|_| ()));
}

/// `CreatureCmd.Kill` followed by the win check the action executor would run.
fn kill(sim: &mut Sim, c: CreatureId) {
    sim.with_cx(|cx| {
        CreatureCmd::kill(cx, c, false)?;
        combat::check_win_condition(cx)?;
        Ok(())
    });
}

fn count_cards(sim: &Sim, id: CardId) -> usize {
    [PileType::Hand, PileType::Draw, PileType::Discard, PileType::Exhaust].iter().map(|p| pile_ids(sim, *p).iter().filter(|c| **c == id).count()).sum()
}

fn s(v: &[(&'static str, &[i32])]) -> Vec<(&'static str, Vec<i32>)> {
    v.iter().map(|(m, h)| (*m, h.to_vec())).collect()
}


fn vigor_bonus(sim: &Sim, c: CreatureId) -> i32 {
    // VigorPower belongs to another package: it adds its amount to every hit of the next attack.
    if power_b(PowerId::VigorPower).ported() {
        power(sim, c, PowerId::VigorPower)
    } else {
        0
    }
}

fn assert_hp_range(seed_prefix: &str, asc: u8, m: MonsterId, lo: i32, hi: i32) {
    let mut seen = Vec::new();
    for i in 0..12 {
        let sim = start(&format!("{seed_prefix}{i}"), asc, &[m]);
        let e = enemy(&sim, 0);
        let h = hp(&sim, e);
        assert!((lo..=hi).contains(&h), "{m:?} asc {asc}: hp {h} outside {lo}..={hi}");
        assert_eq!(h, max_hp(&sim, e));
        seen.push(h);
    }
    assert!(seen.contains(&lo) || seen.contains(&hi) || lo == hi, "{m:?}: never rolled a bound: {seen:?}");
}

// ------------------------------------------------------------------ cultists

/// Incantation (Ritual), then Dark Strike forever; `base` is the strike's damage.
fn cultist(m: MonsterId, asc: u8, ritual: i32, base: i32) {
    let mut sim = start("CULT", asc, &[m]);
    let e = enemy(&sim, 0);
    assert_eq!(turn(&mut sim, e), ("INCANTATION_MOVE", vec![]));
    assert_eq!(power(&sim, e, PowerId::RitualPower), ritual);
    for _ in 0..6 {
        let str_before = strength(&sim, e);
        assert_eq!(turn(&mut sim, e), ("DARK_STRIKE_MOVE", vec![base + str_before]));
    }
}

#[test]
fn calcified_cultist_moves() {
    assert_hp_range("CC", 0, MonsterId::CalcifiedCultist, 38, 41);
    assert_hp_range("CC", 10, MonsterId::CalcifiedCultist, 39, 42);
    cultist(MonsterId::CalcifiedCultist, 0, 2, 9);
    cultist(MonsterId::CalcifiedCultist, 10, 2, 11);
}

#[test]
fn damp_cultist_moves() {
    assert_hp_range("DC", 0, MonsterId::DampCultist, 51, 53);
    assert_hp_range("DC", 10, MonsterId::DampCultist, 52, 54);
    cultist(MonsterId::DampCultist, 0, 5, 1);
    cultist(MonsterId::DampCultist, 10, 6, 3);
}

// ------------------------------------------------------------------ corpse slug + RavenousPower

fn corpse_slug(asc: u8, glomp: i32, ravenous: i32) {
    // StarterMoveIdx 0: Whip Slap first.
    let mut sim = start_spawns("SLUG", asc, vec![Spawn::new(MonsterId::CorpseSlug)]);
    let e = enemy(&sim, 0);
    assert_eq!(power(&sim, e, PowerId::RavenousPower), ravenous);
    assert_eq!(turn(&mut sim, e), ("WHIP_SLAP_MOVE", vec![3, 3]));
    assert_eq!(turn(&mut sim, e), ("GLOMP_MOVE", vec![glomp]));
    assert_eq!(power(&sim, P, PowerId::FrailPower), 0);
    assert_eq!(turn(&mut sim, e), ("GOOP_MOVE", vec![]));
    assert_eq!(power(&sim, P, PowerId::FrailPower), 2);
    assert_eq!(seq(&mut sim, e, 4), s(&[("WHIP_SLAP_MOVE", &[3, 3]), ("GLOMP_MOVE", &[glomp]), ("GOOP_MOVE", &[]), ("WHIP_SLAP_MOVE", &[3, 3])]));
    // StarterMoveIdx 1 and 2 (taken modulo 3).
    let mut sim = start_spawns("SLUG", asc, vec![Spawn::new(MonsterId::CorpseSlug).with(0, 1)]);
    let e = enemy(&sim, 0);
    assert_eq!(seq(&mut sim, e, 3), s(&[("GLOMP_MOVE", &[glomp]), ("GOOP_MOVE", &[]), ("WHIP_SLAP_MOVE", &[3, 3])]));
    let mut sim = start_spawns("SLUG", asc, vec![Spawn::new(MonsterId::CorpseSlug).with(0, 5)]);
    let e = enemy(&sim, 0);
    assert_eq!(seq(&mut sim, e, 3), s(&[("GOOP_MOVE", &[]), ("WHIP_SLAP_MOVE", &[3, 3]), ("GLOMP_MOVE", &[glomp])]));
}

#[test]
fn corpse_slug_moves() {
    assert_hp_range("CS", 0, MonsterId::CorpseSlug, 25, 27);
    assert_hp_range("CS", 10, MonsterId::CorpseSlug, 27, 29);
    corpse_slug(0, 8, 4);
    corpse_slug(10, 9, 5);
}

#[test]
fn corpse_slug_encounters_start_on_different_moves() {
    for (enc, n) in [(EncounterId::CorpseSlugsWeak, 2usize), (EncounterId::CorpseSlugsNormal, 3)] {
        let mut starts = Vec::new();
        for i in 0..8 {
            let sim = start_enc(&format!("SLUGS{i}"), 0, enc);
            assert_eq!(monster_ids(&sim), vec![MonsterId::CorpseSlug; n]);
            let es = enemies(&sim);
            // `num = rng.NextInt(3)`, then consecutive starter indices.
            let first = mstate(&sim, es[0], 0);
            assert!((0..3).contains(&first));
            for (k, e) in es.iter().enumerate() {
                assert_eq!(mstate(&sim, *e, 0), (first + k as i32) % 3);
                let mv = ["WHIP_SLAP_MOVE", "GLOMP_MOVE", "GOOP_MOVE"][((first + k as i32) % 3) as usize];
                assert_eq!(next_move(&sim, *e), mv);
            }
            starts.push(first);
        }
        assert!(starts.iter().any(|v| *v != starts[0]), "the starter index never varied: {starts:?}");
    }
}

#[test]
fn ravenous_power_stuns_and_strengthens_when_a_teammate_dies() {
    for (asc, amount) in [(0u8, 4), (10, 5)] {
        let mut sim = start_enc("RAV", asc, EncounterId::CorpseSlugsWeak);
        let (a, b) = (enemy(&sim, 0), enemy(&sim, 1));
        let announced = next_move(&sim, a);
        kill(&mut sim, b);
        assert!(sim.in_combat());
        assert_eq!(enemies(&sim), vec![a]);
        assert_eq!(strength(&sim, a), amount);
        assert_eq!(next_move(&sim, a), "STUNNED");
        assert_eq!(mstate(&sim, a, 2), 1, "IsRavenous");
        // The stunned turn does nothing but clear the flag; then the slug resumes the move it had announced.
        assert_eq!(turn(&mut sim, a), ("STUNNED", vec![]));
        assert_eq!(mstate(&sim, a, 2), 0);
        assert_eq!(next_move(&sim, a), announced);
        assert_eq!(power(&sim, a, PowerId::RavenousPower), amount, "the power stays");
        // The player's death does not trigger it (other side).
        let before = strength(&sim, a);
        sim.g.creature_mut(P).hp = 1;
        sim.step(Action::EndTurn);
        if !sim.in_combat() {
            assert_eq!(strength(&sim, a), before);
        }
    }
}

// ------------------------------------------------------------------ gremlins

#[test]
fn sneaky_gremlin_moves() {
    assert_hp_range("SG", 0, MonsterId::SneakyGremlin, 10, 14);
    assert_hp_range("SG", 10, MonsterId::SneakyGremlin, 11, 15);
    for (asc, dmg) in [(0u8, 9), (10, 10)] {
        let mut sim = start("SNEAK", asc, &[MonsterId::SneakyGremlin]);
        let e = enemy(&sim, 0);
        assert_eq!(mstate(&sim, e, 0), 0);
        assert_eq!(turn(&mut sim, e), ("SPAWNED_MOVE", vec![]));
        assert_eq!(mstate(&sim, e, 0), 1, "IsAwake");
        assert_eq!(seq(&mut sim, e, 6), vec![("TACKLE_MOVE", vec![dmg]); 6]);
    }
}

#[test]
fn fat_gremlin_moves() {
    assert_hp_range("FG", 0, MonsterId::FatGremlin, 13, 17);
    assert_hp_range("FG", 10, MonsterId::FatGremlin, 14, 18);
    for asc in [0u8, 10] {
        let mut sim = start("FAT", asc, &[MonsterId::FatGremlin, DUMMY]);
        let e = enemy(&sim, 0);
        assert_eq!(turn(&mut sim, e), ("SPAWNED_MOVE", vec![]));
        assert_eq!(mstate(&sim, e, 0), 1, "IsAwake");
        assert_eq!(turn(&mut sim, e), ("FLEE_MOVE", vec![]));
        // It escaped: gone from the enemy list, alive, recorded as escaped; the fight goes on.
        assert_eq!(monster_ids(&sim), vec![DUMMY]);
        assert_eq!(sim.g.combat().escaped, vec![e]);
        assert!(hp(&sim, e) > 0);
        assert!(sim.in_combat());
        end_turns(&mut sim, 4);
        assert!(sim.in_combat());
        // Alone, its escape ends the combat as a victory.
        let mut sim = start("FAT", asc, &[MonsterId::FatGremlin]);
        end_turns(&mut sim, 2);
        assert_eq!(sim.context(), Context::CombatOver { victory: true });
    }
}

fn merc(asc: u8, gimme: i32, smash: i32, hehe: i32) {
    let mut sim = new_sim("MERC", asc, &defends());
    sim.g.players[0].gold = 100;
    sim.start_combat(SandboxCombat::Encounter(EncounterId::GremlinMercNormal));
    tough(&mut sim);
    let e = enemy(&sim, 0);
    assert_eq!(power(&sim, e, PowerId::SurprisePower), 1);
    assert_eq!(power(&sim, e, PowerId::ThieveryPower), 20);
    let thievery = sim.g.get_power(e, PowerId::ThieveryPower).unwrap();
    assert_eq!(sim.g.power(thievery).target, Some(P));
    assert_eq!(turn(&mut sim, e), ("GIMME_MOVE", vec![gimme, gimme]));
    assert_eq!(sim.g.players[0].gold, 80);
    assert_eq!(turn(&mut sim, e), ("DOUBLE_SMASH_MOVE", vec![smash, smash]));
    assert_eq!(sim.g.players[0].gold, 60);
    assert_eq!(power(&sim, P, PowerId::WeakPower), 2);
    assert_eq!(turn(&mut sim, e), ("HEHE_MOVE", vec![hehe]));
    assert_eq!(sim.g.players[0].gold, 40);
    assert_eq!(strength(&sim, e), 2);
    assert_eq!(turn(&mut sim, e), ("GIMME_MOVE", vec![gimme + 2, gimme + 2]));
    assert_eq!(sim.g.players[0].gold, 20);
    assert_eq!(turn(&mut sim, e), ("DOUBLE_SMASH_MOVE", vec![smash + 2, smash + 2]));
    assert_eq!(sim.g.players[0].gold, 0);
    assert_eq!(sim.g.power(thievery).data[0], 100, "DynamicVars.Gold: everything stolen so far");
    // Nothing left to steal.
    assert_eq!(turn(&mut sim, e), ("HEHE_MOVE", vec![hehe + 2]));
    assert_eq!(sim.g.players[0].gold, 0);
    assert_eq!(sim.g.power(thievery).data[0], 100);
    assert_eq!(strength(&sim, e), 4);
    assert_eq!(turn(&mut sim, e), ("GIMME_MOVE", vec![gimme + 4, gimme + 4]));
}

#[test]
fn gremlin_merc_moves_and_thievery() {
    assert_hp_range("GM", 0, MonsterId::GremlinMerc, 47, 49);
    assert_hp_range("GM", 10, MonsterId::GremlinMerc, 51, 53);
    // All three damage numbers key off ToughEnemies in the C#.
    merc(0, 7, 6, 8);
    merc(10, 8, 7, 9);
}

#[test]
fn thievery_steals_at_most_what_the_player_has() {
    let mut sim = new_sim("THIEF", 0, &defends());
    sim.g.players[0].gold = 27;
    sim.start_combat(SandboxCombat::Encounter(EncounterId::GremlinMercNormal));
    tough(&mut sim);
    let e = enemy(&sim, 0);
    let thievery = sim.g.get_power(e, PowerId::ThieveryPower).unwrap();
    sim.step(Action::EndTurn);
    assert_eq!((sim.g.players[0].gold, sim.g.power(thievery).data[0]), (7, 20));
    sim.step(Action::EndTurn);
    assert_eq!((sim.g.players[0].gold, sim.g.power(thievery).data[0]), (0, 27));
    sim.step(Action::EndTurn);
    assert_eq!((sim.g.players[0].gold, sim.g.power(thievery).data[0]), (0, 27));
}

#[test]
fn surprise_power_spawns_the_gremlins_and_hands_the_loot_to_the_fat_one() {
    for (asc, tackle) in [(0u8, 9), (10, 10)] {
        let mut sim = new_sim("SURPRISE", asc, &defends());
        sim.g.players[0].gold = 50;
        sim.start_combat(SandboxCombat::Encounter(EncounterId::GremlinMercNormal));
        tough(&mut sim);
        let gold = encounter_b(EncounterId::GremlinMercNormal);
        let merc = enemy(&sim, 0);
        end_turns(&mut sim, 2);
        assert_eq!(sim.g.players[0].gold, 10);
        assert_eq!(gold.gold_proportion(&sim.g), 1.0);
        kill(&mut sim, merc);
        // The combat does not end: Sneaky and Fat Gremlin appear, in that order.
        assert!(sim.in_combat());
        assert_eq!(monster_ids(&sim), vec![MonsterId::SneakyGremlin, MonsterId::FatGremlin]);
        let (sneaky, fat) = (enemy(&sim, 0), enemy(&sim, 1));
        assert_eq!(power(&sim, fat, PowerId::HeistPower), 40);
        let heist = sim.g.get_power(fat, PowerId::HeistPower).unwrap();
        assert_eq!(sim.g.power(heist).target, Some(P));
        assert_eq!(sim.g.power(heist).applier, Some(merc));
        assert_eq!(power(&sim, sneaky, PowerId::HeistPower), 0);
        assert_eq!(sim.g.combat().encounter_state[0], 1, "MarkGoldStolen");
        assert_eq!(gold.gold_proportion(&sim.g), 1.0, "the Fat Gremlin has not escaped");
        // Both wake up on the first enemy turn, then one tackles and the other flees with the gold.
        let t = turn_all(&mut sim);
        assert_eq!(moves_of(&t), vec!["SPAWNED_MOVE", "SPAWNED_MOVE"]);
        let t = turn_all(&mut sim);
        assert_eq!(t, vec![(sneaky, "TACKLE_MOVE", vec![tackle]), (fat, "FLEE_MOVE", vec![])]);
        assert_eq!(monster_ids(&sim), vec![MonsterId::SneakyGremlin]);
        assert_eq!(gold.gold_proportion(&sim.g), 0.0, "escaped with stolen gold");
        assert_eq!(sim.g.players[0].gold, 10);
        kill(&mut sim, sneaky);
        assert_eq!(sim.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn gremlin_merc_gold_proportion_without_stolen_gold() {
    let mut sim = new_sim("BROKE", 0, &defends());
    sim.g.players[0].gold = 0;
    sim.start_combat(SandboxCombat::Encounter(EncounterId::GremlinMercNormal));
    tough(&mut sim);
    let gold = encounter_b(EncounterId::GremlinMercNormal);
    let merc = enemy(&sim, 0);
    sim.step(Action::EndTurn);
    kill(&mut sim, merc);
    let fat = enemy(&sim, 1);
    // Nothing was stolen: no HeistPower (an amount of 0 is not applied), no stolen-gold mark.
    assert_eq!(power(&sim, fat, PowerId::HeistPower), 0);
    assert!(!sim.g.has_power(fat, PowerId::HeistPower));
    assert_eq!(sim.g.combat().encounter_state[0], 0);
    end_turns(&mut sim, 2);
    assert_eq!(monster_ids(&sim), vec![MonsterId::SneakyGremlin]);
    assert_eq!(gold.gold_proportion(&sim.g), 0.5);
}

#[test]
fn heist_power_returns_the_gold_as_a_reward_when_its_owner_dies() {
    use sts2::core::run::types::{Phase, Reward};
    sts2::init();
    let mut sim = Sim::new_run("HEIST", CharacterId::Ironclad, 0);
    // Leave Neow's choice aside and fight in the run's context.
    sim.pending = None;
    assert!(sim.g.in_run());
    sim.g.players[0].gold = 99;
    sim.start_combat(SandboxCombat::Encounter(EncounterId::GremlinMercNormal));
    sim.g.run_mut().phase = Phase::Combat;
    tough(&mut sim);
    let merc = enemy(&sim, 0);
    end_turns(&mut sim, 3);
    assert_eq!(sim.g.players[0].gold, 39);
    kill(&mut sim, merc);
    let (sneaky, fat) = (enemy(&sim, 0), enemy(&sim, 1));
    assert_eq!(power(&sim, fat, PowerId::HeistPower), 60);
    // Killing someone else returns nothing.
    kill(&mut sim, sneaky);
    assert!(sim.g.run().extra_rewards.is_empty());
    assert!(sim.in_combat());
    sim.with_cx(|cx| CreatureCmd::kill(cx, fat, false));
    assert_eq!(sim.g.run().extra_rewards, vec![(sts2::core::state::PlayerId::P0, Reward::Gold { min: 60, max: 60, amount: Some(60), stolen_back: true, rng: None })]);
    assert_eq!(encounter_b(EncounterId::GremlinMercNormal).gold_proportion(&sim.g), 1.0, "killed, not escaped");
}

// ------------------------------------------------------------------ fossil stalker + SuckPower

#[test]
fn fossil_stalker_moves() {
    assert_hp_range("FS", 0, MonsterId::FossilStalker, 51, 53);
    assert_hp_range("FS", 10, MonsterId::FossilStalker, 54, 56);
    for (asc, tackle, latch, lash) in [(0u8, 9, 12, 3), (10, 11, 14, 4)] {
        let mut sim = start("FOSSIL", asc, &[MonsterId::FossilStalker]);
        let e = enemy(&sim, 0);
        assert_eq!(power(&sim, e, PowerId::SuckPower), 3);
        let mut moves = Vec::new();
        for _ in 0..10 {
            let str_before = strength(&sim, e);
            let frail_before = power(&sim, P, PowerId::FrailPower);
            let (mv, hits) = turn(&mut sim, e);
            let (base, n) = match mv {
                "TACKLE_MOVE" => (tackle, 1),
                "LATCH_MOVE" => (latch, 1),
                "LASH_MOVE" => (lash, 2),
                other => panic!("unexpected move {other}"),
            };
            assert_eq!(hits, vec![base + str_before; n], "{mv}");
            // SuckPower: 3 Strength per hit that dealt unblocked damage, gained after the attack.
            assert_eq!(strength(&sim, e), str_before + 3 * n as i32);
            if mv == "TACKLE_MOVE" {
                assert!(power(&sim, P, PowerId::FrailPower) >= 1 && power(&sim, P, PowerId::FrailPower) >= frail_before);
            }
            moves.push(mv);
        }
        // Opens with Latch; then a uniform random pick where no move may come three times in a row.
        assert_eq!(
            moves,
            vec!["LATCH_MOVE", "LATCH_MOVE", "LASH_MOVE", "TACKLE_MOVE", "TACKLE_MOVE", "LATCH_MOVE", "LATCH_MOVE", "LASH_MOVE", "LATCH_MOVE", "LATCH_MOVE"]
        );
    }
    // The repeat rule over many seeds.
    for i in 0..20 {
        let mut sim = start(&format!("FOSSILR{i}"), 0, &[MonsterId::FossilStalker]);
        let e = enemy(&sim, 0);
        let moves: Vec<&str> = (0..12).map(|_| turn(&mut sim, e).0).collect();
        assert_eq!(moves[0], "LATCH_MOVE");
        assert!(moves.windows(3).all(|w| !(w[0] == w[1] && w[1] == w[2])), "{moves:?}");
    }
}

#[test]
fn suck_power_ignores_fully_blocked_hits_and_other_attackers() {
    let mut sim = start("SUCK", 0, &[MonsterId::FossilStalker]);
    let e = enemy(&sim, 0);
    // Latch for 12 into 12 Block: no unblocked damage, no Strength.
    sim.g.creature_mut(P).block = 12;
    assert_eq!(turn(&mut sim, e), ("LATCH_MOVE", vec![12]));
    assert_eq!(strength(&sim, e), 0);
    // The player's attacks do not feed it.
    let mut sim = start_deck("SUCK", 0, &[(STRIKE, 0); 5], &[MonsterId::FossilStalker]);
    let e = enemy(&sim, 0);
    play(&mut sim, STRIKE, Some(e));
    assert_eq!(strength(&sim, e), 0);
    assert_eq!(strength(&sim, P), 0);
}

/// C# `SuckPower.AfterAttack` removes the pet owner's result from the command's own per-hit lists
/// (`command.Results.ToList()` copies only the outer list), so an `AfterAttack` listener that runs
/// after it no longer sees that result. Review finding content-monsters-ud-hive L1.
#[test]
fn suck_power_prunes_the_pet_owners_result_for_later_after_attack_listeners() {
    use sts2::core::prelude::OstyCmd;
    let wounds = |sim: &Sim| sim.g.combat_cards_of(PlayerId::P0).iter().filter(|c| sim.g.card(**c).id == CardId::Wound).count();
    for with_suck in [true, false] {
        let mut sim = start("SUCKPET", 0, &[MonsterId::FossilStalker]);
        let e = enemy(&sim, 0);
        if !with_suck {
            let p = sim.g.get_power(e, PowerId::SuckPower).unwrap();
            sim.with_cx(|cx| sts2::core::prelude::PowerCmd::remove(cx, p));
        }
        // A later `AfterAttack` listener on the same attacker: one Wound per player hit with unblocked damage.
        apply_power(&mut sim, e, PowerId::PainfulStabsPower, 1);
        // Osty (5 HP) takes the Latch (12): it dies and the other 7 reach the player, so the hit has
        // a result for Osty and one for the player.
        sim.with_cx(|cx| OstyCmd::summon(cx, PlayerId::P0, Dec::from_i32(5), None).map(|_| ()));
        let hp0 = hp(&sim, P);
        assert_eq!(turn(&mut sim, e).0, "LATCH_MOVE");
        assert_eq!(hp(&sim, P), hp0 - 7);
        if with_suck {
            // Osty's result has unblocked damage: one counted hit. The player's result is gone for Painful Stabs.
            assert_eq!(strength(&sim, e), 3);
            assert_eq!(wounds(&sim), 0);
        } else {
            assert_eq!(wounds(&sim), 1);
        }
    }
}

// ------------------------------------------------------------------ living fog + gas bomb

#[test]
fn gas_bomb_explodes_and_dies() {
    for (asc, max, dmg) in [(0u8, 7, 8), (10, 8, 9)] {
        let mut sim = start("BOMB", asc, &[MonsterId::GasBomb, DUMMY]);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(power(&sim, e, PowerId::MinionPower), 1);
        assert_eq!(turn(&mut sim, e), ("EXPLODE_MOVE", vec![dmg]));
        assert_eq!(mstate(&sim, e, 0), 1, "HasExploded");
        assert_eq!(hp(&sim, e), 0);
        assert_eq!(monster_ids(&sim), vec![DUMMY]);
        assert!(sim.in_combat());
        end_turns(&mut sim, 5);
        assert!(sim.in_combat());
    }
}

#[test]
fn living_fog_moves_and_bombs() {
    for (asc, max, gas, bloat, blast, bomb) in [(0u8, 80, 8, 5, 8, 8), (10, 82, 9, 6, 9, 9)] {
        let mut sim = start_enc("FOG", asc, EncounterId::LivingFogNormal);
        assert_eq!(monster_ids(&sim), vec![MonsterId::LivingFog]);
        let fog = enemy(&sim, 0);
        assert_eq!((hp(&sim, fog), max_hp(&sim, fog)), (max, max));
        assert_eq!(turn(&mut sim, fog), ("ADVANCED_GAS_MOVE", vec![gas]));
        assert_eq!(power(&sim, P, PowerId::SmoggyPower), 1);
        // Bloat summons a Gas Bomb into the first free slot, then attacks.
        assert_eq!(turn(&mut sim, fog), ("BLOAT_MOVE", vec![bloat]));
        assert_eq!(monster_ids(&sim), vec![MonsterId::GasBomb, MonsterId::LivingFog]);
        let b1 = enemy(&sim, 0);
        assert_eq!(sim.g.creature(b1).slot, 0, "bomb1");
        assert_eq!(sim.g.creature(fog).slot, 5, "livingFog");
        assert_eq!(next_move(&sim, b1), "EXPLODE_MOVE");
        // The bomb (summoned last turn, so it did not act then) blows up before the fog moves.
        let t = turn_all(&mut sim);
        assert_eq!(t, vec![(b1, "EXPLODE_MOVE", vec![bomb]), (fog, "SUPER_GAS_BLAST_MOVE", vec![blast])]);
        assert_eq!(monster_ids(&sim), vec![MonsterId::LivingFog]);
        assert_eq!(turn(&mut sim, fog), ("BLOAT_MOVE", vec![bloat]));
        let b2 = enemy(&sim, 0);
        assert_ne!(b2, b1);
        assert_eq!(sim.g.creature(b2).slot, 0, "bomb1 is free again");
        let t = turn_all(&mut sim);
        assert_eq!(t, vec![(b2, "EXPLODE_MOVE", vec![bomb]), (fog, "SUPER_GAS_BLAST_MOVE", vec![blast])]);
        assert_eq!(turn(&mut sim, fog), ("BLOAT_MOVE", vec![bloat]));
        // Bombs are minions: killing the fog kills them and wins the fight.
        assert_eq!(monster_ids(&sim), vec![MonsterId::GasBomb, MonsterId::LivingFog]);
        kill(&mut sim, fog);
        assert_eq!(sim.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn living_fog_keeps_bloating_while_bombs_survive_only_until_they_explode() {
    // Without an encounter there are no slots, so Bloat only attacks.
    let mut sim = start("FOGS", 0, &[MonsterId::LivingFog]);
    let fog = enemy(&sim, 0);
    assert_eq!(seq(&mut sim, fog, 4), s(&[("ADVANCED_GAS_MOVE", &[8]), ("BLOAT_MOVE", &[5]), ("SUPER_GAS_BLAST_MOVE", &[8]), ("BLOAT_MOVE", &[5])]));
    assert_eq!(monster_ids(&sim), vec![MonsterId::LivingFog]);
}

// ------------------------------------------------------------------ haunted ship

#[test]
fn haunted_ship_moves() {
    for (asc, max, swipe, stomp) in [(0u8, 63, 13, 4), (10, 67, 14, 5)] {
        let mut sim = start("SHIP", asc, &[MonsterId::HauntedShip]);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(turn(&mut sim, e), ("HAUNT_MOVE", vec![]));
        assert_eq!(power(&sim, P, PowerId::WeakPower), 3);
        assert_eq!(count_cards(&sim, CardId::Dazed), 5);
        assert_eq!(
            seq(&mut sim, e, 6),
            s(&[
                ("SWIPE_MOVE", &[swipe]),
                ("STOMP_MOVE", &[stomp, stomp, stomp]),
                ("SWIPE_MOVE", &[swipe]),
                ("STOMP_MOVE", &[stomp, stomp, stomp]),
                ("SWIPE_MOVE", &[swipe]),
                ("STOMP_MOVE", &[stomp, stomp, stomp]),
            ])
        );
        assert_eq!(count_cards(&sim, CardId::Dazed), 5, "Haunt is only used once");
    }
}

// ------------------------------------------------------------------ lagavulin matriarch + AsleepPower

#[test]
fn lagavulin_matriarch_sleeps_three_turns_then_cycles() {
    for (asc, max, slash, slash2, block2, disembowel) in [(0u8, 222, 19, 12, 12, 9), (10, 233, 21, 14, 14, 10)] {
        let mut sim = start_enc("LAGA", asc, EncounterId::LagavulinMatriarchBoss);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(power(&sim, e, PowerId::PlatingPower), 12);
        assert_eq!(power(&sim, e, PowerId::AsleepPower), 3);
        assert_eq!(mstate(&sim, e, 0), 0, "IsAwake");
        assert_eq!(turn(&mut sim, e), ("SLEEP_MOVE", vec![]));
        assert_eq!(power(&sim, e, PowerId::AsleepPower), 2);
        assert_eq!(turn(&mut sim, e), ("SLEEP_MOVE", vec![]));
        assert_eq!(power(&sim, e, PowerId::AsleepPower), 1);
        assert!(sim.g.has_power(e, PowerId::PlatingPower));
        assert_eq!(turn(&mut sim, e), ("SLEEP_MOVE", vec![]));
        // The third enemy turn end strips the Plating (very early) and the last Asleep stack.
        assert!(!sim.g.has_power(e, PowerId::AsleepPower));
        assert!(!sim.g.has_power(e, PowerId::PlatingPower));
        assert_eq!(mstate(&sim, e, 0), 1, "IsAwake");
        assert_eq!(turn(&mut sim, e), ("SLASH_MOVE", vec![slash]));
        assert_eq!(turn(&mut sim, e), ("DISEMBOWEL_MOVE", vec![disembowel, disembowel]));
        assert_eq!(turn(&mut sim, e), ("SLASH2_MOVE", vec![slash2]));
        assert_eq!(block(&sim, e), block2);
        assert_eq!(turn(&mut sim, e), ("SOUL_SIPHON_MOVE", vec![]));
        assert_eq!((strength(&sim, P), power(&sim, P, PowerId::DexterityPower), strength(&sim, e)), (-2, -2, 2));
        assert_eq!(turn(&mut sim, e), ("SLASH_MOVE", vec![slash + 2]));
        assert_eq!(turn(&mut sim, e), ("DISEMBOWEL_MOVE", vec![disembowel + 2, disembowel + 2]));
        assert_eq!(turn(&mut sim, e), ("SLASH2_MOVE", vec![slash2 + 2]));
        assert_eq!(turn(&mut sim, e), ("SOUL_SIPHON_MOVE", vec![]));
        assert_eq!((strength(&sim, P), power(&sim, P, PowerId::DexterityPower), strength(&sim, e)), (-4, -4, 4));
    }
}

#[test]
fn asleep_power_wakes_the_matriarch_when_she_loses_hp() {
    for (asc, slash) in [(0u8, 19), (10, 21)] {
        let mut sim = start_enc("WAKE", asc, EncounterId::LagavulinMatriarchBoss);
        let e = enemy(&sim, 0);
        // Fully blocked damage does not wake her.
        sim.g.creature_mut(e).block = 50;
        sim.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(10), ValueProp::UNPOWERED, None, None).map(|_| ()));
        assert_eq!(power(&sim, e, PowerId::AsleepPower), 3);
        assert_eq!(next_move(&sim, e), "SLEEP_MOVE");
        hurt(&mut sim, e, 5);
        assert!(!sim.g.has_power(e, PowerId::AsleepPower));
        assert!(!sim.g.has_power(e, PowerId::PlatingPower));
        assert_eq!(mstate(&sim, e, 0), 1, "IsAwake");
        // Stunned for a turn, then Slash and the normal cycle.
        assert_eq!(turn(&mut sim, e), ("STUNNED", vec![]));
        assert_eq!(turn(&mut sim, e), ("SLASH_MOVE", vec![slash]));
        assert_eq!(turn(&mut sim, e).0, "DISEMBOWEL_MOVE");
    }
}

// ------------------------------------------------------------------ phantasmal gardeners + SkittishPower

#[test]
fn phantasmal_gardener_moves() {
    for (asc, lo, hi, enlarge, skittish) in [(0u8, 26, 31, 2, 6), (10, 27, 32, 3, 7)] {
        let mut sim = start_enc("GARDEN", asc, EncounterId::PhantasmalGardenersElite);
        assert_eq!(monster_ids(&sim), vec![MonsterId::PhantasmalGardener; 4]);
        let es = enemies(&sim);
        let mut hps: Vec<i32> = es.iter().map(|e| hp(&sim, *e)).collect();
        assert!(hps.iter().all(|h| (lo..=hi).contains(h)), "{hps:?}");
        hps.sort();
        hps.dedup();
        assert_eq!(hps.len(), 4, "HP values are unique per side");
        for (i, e) in es.iter().enumerate() {
            assert_eq!(sim.g.creature(*e).slot, i as i8);
            assert_eq!(power(&sim, *e, PowerId::SkittishPower), skittish);
        }
        // first: Flail, second: Bite, third: Lash, fourth: Enlarge; then Bite -> Lash -> Flail -> Enlarge.
        let cycle = ["BITE_MOVE", "LASH_MOVE", "FLAIL_MOVE", "ENLARGE_MOVE"];
        let offsets = [2usize, 0, 1, 3];
        for round in 0..8 {
            let strs: Vec<i32> = es.iter().map(|e| strength(&sim, *e)).collect();
            let t = turn_all(&mut sim);
            for (i, (c, mv, hits)) in t.iter().enumerate() {
                assert_eq!(*c, es[i]);
                assert_eq!(*mv, cycle[(offsets[i] + round) % 4], "gardener {i} round {round}");
                let expect = match *mv {
                    "BITE_MOVE" => vec![5 + strs[i]],
                    "LASH_MOVE" => vec![7 + strs[i]],
                    "FLAIL_MOVE" => vec![1 + strs[i]; 3],
                    _ => vec![],
                };
                assert_eq!(*hits, expect, "gardener {i} round {round} {mv}");
                if *mv == "ENLARGE_MOVE" {
                    assert_eq!(strength(&sim, *c), strs[i] + enlarge);
                }
            }
        }
        // Two Enlarges each after eight rounds.
        for e in &es {
            assert_eq!(strength(&sim, *e), 2 * enlarge);
            assert_eq!(mstate(&sim, *e, 0), 2, "EnlargeTriggers");
        }
    }
}

fn start_deck(seed: &str, asc: u8, deck: &[(CardId, u8)], monsters: &[MonsterId]) -> Sim {
    let mut s = new_sim(seed, asc, deck);
    fight(&mut s, monsters);
    tough(&mut s);
    s
}

#[test]
fn skittish_power_blocks_once_per_turn_after_a_card_attack_draws_blood() {
    for (asc, amount) in [(0u8, 6), (10, 7)] {
        let mut sim = new_sim("SKIT", asc, &[(STRIKE, 0); 5]);
        sim.start_combat(SandboxCombat::Encounter(EncounterId::PhantasmalGardenersElite));
        tough(&mut sim);
        let (a, b) = (enemy(&sim, 0), enemy(&sim, 1));
        let hp0 = hp(&sim, a);
        // Damage that is not a card attack does not trigger it.
        hurt(&mut sim, b, 1);
        assert_eq!(block(&sim, b), 0);
        play(&mut sim, STRIKE, Some(a));
        assert_eq!((hp(&sim, a), block(&sim, a)), (hp0 - 6, amount));
        // The second Strike is absorbed by that Block; the third hits HP but grants no more Block this turn.
        play(&mut sim, STRIKE, Some(a));
        assert_eq!((hp(&sim, a), block(&sim, a)), (hp0 - 6 - (6 - amount).max(0), (amount - 6).max(0)));
        let (hp1, blk1) = (hp(&sim, a), block(&sim, a));
        play(&mut sim, STRIKE, Some(a));
        assert_eq!(hp(&sim, a), hp1 - (6 - blk1));
        assert_eq!(block(&sim, a), 0);
        assert_eq!(block(&sim, b), 0, "only the gardener that was hit");
        // Reset at the end of the player's turn: it works again next turn.
        sim.step(Action::EndTurn);
        let hp2 = hp(&sim, a);
        play(&mut sim, STRIKE, Some(a));
        assert_eq!((hp(&sim, a), block(&sim, a)), (hp2 - 6, amount));
    }
}

// ------------------------------------------------------------------ punch construct

#[test]
fn punch_construct_moves() {
    for (asc, max, strong, fast) in [(0u8, 55, 14, 5), (10, 60, 16, 6)] {
        let mut sim = start_enc("PUNCH", asc, EncounterId::PunchConstructNormal);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(power(&sim, e, PowerId::ArtifactPower), 1);
        assert_eq!(turn(&mut sim, e), ("READY_MOVE", vec![]));
        assert_eq!(block(&sim, e), 10);
        assert_eq!(turn(&mut sim, e), ("FAST_PUNCH_MOVE", vec![fast, fast]));
        assert_eq!(power(&sim, P, PowerId::FrailPower), 1);
        assert_eq!(block(&sim, e), 0);
        assert_eq!(
            seq(&mut sim, e, 5),
            s(&[("STRONG_PUNCH_MOVE", &[strong]), ("READY_MOVE", &[]), ("FAST_PUNCH_MOVE", &[fast, fast]), ("STRONG_PUNCH_MOVE", &[strong]), ("READY_MOVE", &[])])
        );
        // StartsWithFastPunch and StartingHpReduction (set by whoever spawns it).
        let mut sim = start_spawns("PUNCH", asc, vec![Spawn::new(MonsterId::PunchConstruct).with(0, 1).with(1, 20)]);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max - 20, max));
        assert_eq!(seq(&mut sim, e, 3), s(&[("FAST_PUNCH_MOVE", &[fast, fast]), ("STRONG_PUNCH_MOVE", &[strong]), ("READY_MOVE", &[])]));
        // The reduction never takes it below 1 HP.
        let sim = start_spawns("PUNCH", asc, vec![Spawn::new(MonsterId::PunchConstruct).with(1, 500)]);
        assert_eq!(hp(&sim, enemy(&sim, 0)), 1);
    }
}

// ------------------------------------------------------------------ seapunk

#[test]
fn seapunk_moves() {
    assert_hp_range("SP", 0, MonsterId::Seapunk, 44, 46);
    assert_hp_range("SP", 10, MonsterId::Seapunk, 47, 49);
    for (asc, kick, blk, st) in [(0u8, 11, 7, 1), (10, 13, 8, 2)] {
        let mut sim = start_enc("PUNK", asc, EncounterId::SeapunkWeak);
        let e = enemy(&sim, 0);
        assert_eq!(turn(&mut sim, e), ("SEA_KICK_MOVE", vec![kick]));
        assert_eq!(turn(&mut sim, e), ("SPINNING_KICK_MOVE", vec![2; 4]));
        assert_eq!(turn(&mut sim, e), ("BUBBLE_BURP_MOVE", vec![]));
        assert_eq!((block(&sim, e), strength(&sim, e)), (blk, st));
        assert_eq!(turn(&mut sim, e), ("SEA_KICK_MOVE", vec![kick + st]));
        assert_eq!(block(&sim, e), 0);
        assert_eq!(turn(&mut sim, e), ("SPINNING_KICK_MOVE", vec![2 + st; 4]));
        assert_eq!(turn(&mut sim, e), ("BUBBLE_BURP_MOVE", vec![]));
        assert_eq!(turn(&mut sim, e), ("SEA_KICK_MOVE", vec![kick + 2 * st]));
    }
}

// ------------------------------------------------------------------ sewer clam

#[test]
fn sewer_clam_moves() {
    for (asc, max, jet, plating) in [(0u8, 56, 10, 8), (10, 58, 11, 9)] {
        let mut sim = start_enc("CLAM", asc, EncounterId::SewerClamNormal);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(power(&sim, e, PowerId::PlatingPower), plating);
        assert_eq!(turn(&mut sim, e), ("JET_MOVE", vec![jet]));
        assert_eq!(turn(&mut sim, e), ("PRESSURIZE_MOVE", vec![]));
        assert_eq!(strength(&sim, e), 4);
        assert_eq!(
            seq(&mut sim, e, 5),
            s(&[("JET_MOVE", &[jet + 4]), ("PRESSURIZE_MOVE", &[]), ("JET_MOVE", &[jet + 8]), ("PRESSURIZE_MOVE", &[]), ("JET_MOVE", &[jet + 12])])
        );
    }
}

// ------------------------------------------------------------------ skulking colony + HardenedShellPower

#[test]
fn skulking_colony_moves() {
    for (asc, max, inertia, zoom, stabs, gain) in [(0u8, 75, 9, 14, 7, 2), (10, 80, 11, 16, 8, 4)] {
        let mut sim = start_enc("COLONY", asc, EncounterId::SkulkingColonyElite);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(power(&sim, e, PowerId::HardenedShellPower), 20);
        assert_eq!(
            seq(&mut sim, e, 8),
            s(&[
                ("ZOOM_MOVE", &[zoom]),
                ("ZOOM_MOVE_2", &[zoom]),
                ("INERTIA_MOVE", &[inertia]),
                ("PIERCING_STABS_MOVE", &[stabs + gain, stabs + gain]),
                ("ZOOM_MOVE", &[zoom + gain]),
                ("ZOOM_MOVE_2", &[zoom + gain]),
                ("INERTIA_MOVE", &[inertia + gain]),
                ("PIERCING_STABS_MOVE", &[stabs + 2 * gain, stabs + 2 * gain]),
            ])
        );
        assert_eq!(strength(&sim, e), 2 * gain);
    }
}

#[test]
fn hardened_shell_caps_hp_loss_per_turn() {
    let mut sim = start_deck("SHELL", 0, &[(STRIKE, 0); 5], &[MonsterId::SkulkingColony]);
    let e = enemy(&sim, 0);
    let shell = sim.g.get_power(e, PowerId::HardenedShellPower).unwrap();
    let display = |sim: &Sim| power_b(PowerId::HardenedShellPower).display_amount(&sim.g, shell);
    assert_eq!(display(&sim), 20);
    play(&mut sim, STRIKE, Some(e));
    assert_eq!(hp(&sim, e), 75 - 6);
    assert_eq!(display(&sim), 14);
    assert_eq!(sim.g.creature(e).hp_display, HpDisplay::Normal);
    // 30 damage, but only 14 more may be lost this turn.
    hurt(&mut sim, e, 30);
    assert_eq!(hp(&sim, e), 75 - 20);
    assert_eq!(display(&sim), 0);
    assert_eq!(sim.g.creature(e).hp_display, HpDisplay::InfiniteWithNumbers);
    play(&mut sim, STRIKE, Some(e));
    hurt(&mut sim, e, 99);
    assert_eq!(hp(&sim, e), 75 - 20);
    assert_eq!(power(&sim, e, PowerId::HardenedShellPower), 20, "the amount itself never changes");
    // Fully blocked damage does not count against the cap.
    sim.step(Action::EndTurn);
    assert_eq!(display(&sim), 20, "reset when a side's turn starts");
    assert_eq!(sim.g.creature(e).hp_display, HpDisplay::Normal);
    sim.g.creature_mut(e).block = 6;
    play(&mut sim, STRIKE, Some(e));
    assert_eq!((hp(&sim, e), display(&sim)), (55, 20));
    hurt(&mut sim, e, 25);
    assert_eq!(hp(&sim, e), 35);
    // It also resets at the start of the enemy turn, so a second 20 can be lost during it.
    let mut sim = start("SHELL2", 0, &[MonsterId::SkulkingColony]);
    let e = enemy(&sim, 0);
    hurt(&mut sim, e, 100);
    assert_eq!(hp(&sim, e), 55);
    // Another creature's damage is untouched.
    let before = player_hp(&sim);
    hurt(&mut sim, P, 50);
    assert_eq!(player_hp(&sim), before - 50);
}

// ------------------------------------------------------------------ sludge spinner

#[test]
fn sludge_spinner_moves() {
    assert_hp_range("SS", 0, MonsterId::SludgeSpinner, 37, 39);
    assert_hp_range("SS", 10, MonsterId::SludgeSpinner, 41, 42);
    for (asc, oil, slam, rage) in [(0u8, 8, 11, 6), (10, 9, 12, 7)] {
        let mut sim = start_enc("SLUDGE", asc, EncounterId::SludgeSpinnerWeak);
        let e = enemy(&sim, 0);
        let mut moves = Vec::new();
        for _ in 0..10 {
            let str_before = strength(&sim, e);
            let (mv, hits) = turn(&mut sim, e);
            match mv {
                "OIL_SPRAY_MOVE" => {
                    assert_eq!(hits, vec![oil + str_before]);
                    assert!(power(&sim, P, PowerId::WeakPower) >= 1);
                    assert_eq!(strength(&sim, e), str_before);
                }
                "SLAM_MOVE" => {
                    assert_eq!(hits, vec![slam + str_before]);
                    assert_eq!(strength(&sim, e), str_before);
                }
                "RAGE_MOVE" => {
                    assert_eq!(hits, vec![rage + str_before]);
                    assert_eq!(strength(&sim, e), str_before + 3);
                }
                other => panic!("unexpected move {other}"),
            }
            moves.push(mv);
        }
        assert_eq!(moves.len(), 10);
    }
    // Opens with Oil Spray; afterwards a uniform pick that never repeats the previous move.
    let golden = |seed: &str| -> Vec<&'static str> {
        let mut sim = start(seed, 0, &[MonsterId::SludgeSpinner]);
        let e = enemy(&sim, 0);
        (0..10).map(|_| turn(&mut sim, e).0).collect()
    };
    assert_eq!(
        golden("SLUDGE"),
        vec!["OIL_SPRAY_MOVE", "RAGE_MOVE", "OIL_SPRAY_MOVE", "SLAM_MOVE", "RAGE_MOVE", "SLAM_MOVE", "OIL_SPRAY_MOVE", "RAGE_MOVE", "OIL_SPRAY_MOVE", "RAGE_MOVE"]
    );
    for i in 0..20 {
        let moves = golden(&format!("SLUDGER{i}"));
        assert_eq!(moves[0], "OIL_SPRAY_MOVE");
        assert!(moves.windows(2).all(|w| w[0] != w[1]), "{moves:?}");
    }
}

// ------------------------------------------------------------------ soul fysh

#[test]
fn soul_fysh_moves() {
    for (asc, max, de_gas, scream, gaze) in [(0u8, 211, 16, 13, 7), (10, 221, 17, 15, 8)] {
        let mut sim = start_enc("FYSH", asc, EncounterId::SoulFyshBoss);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(turn(&mut sim, e), ("BECKON_MOVE", vec![]));
        assert_eq!(count_cards(&sim, CardId::Beckon), 2);
        assert_eq!(turn(&mut sim, e), ("DE_GAS_MOVE", vec![de_gas]));
        assert_eq!(turn(&mut sim, e), ("GAZE_MOVE", vec![gaze]));
        assert_eq!(count_cards(&sim, CardId::Beckon), 3);
        assert_eq!(turn(&mut sim, e), ("FADE_MOVE", vec![]));
        assert_eq!(mstate(&sim, e, 0), 1, "IsInvisible");
        assert!(power(&sim, e, PowerId::IntangiblePower) >= 1);
        assert_eq!(turn(&mut sim, e), ("SCREAM_MOVE", vec![scream]));
        assert_eq!(mstate(&sim, e, 0), 0, "IsInvisible");
        assert_eq!(power(&sim, P, PowerId::VulnerablePower), 3);
        assert_eq!(turn(&mut sim, e), ("BECKON_MOVE", vec![]));
        assert_eq!(count_cards(&sim, CardId::Beckon), 5);
        // The player is still Vulnerable: 16 * 1.5 = 24, 17 * 1.5 = 25.5 -> 25.
        assert_eq!(power(&sim, P, PowerId::VulnerablePower), 2);
        assert_eq!(turn(&mut sim, e), ("DE_GAS_MOVE", vec![de_gas * 3 / 2]));
        assert_eq!(turn(&mut sim, e), ("GAZE_MOVE", vec![gaze * 3 / 2]));
        assert_eq!(turn(&mut sim, e), ("FADE_MOVE", vec![]));
        assert_eq!(power(&sim, P, PowerId::VulnerablePower), 0);
        assert_eq!(turn(&mut sim, e), ("SCREAM_MOVE", vec![scream]));
    }
}

#[test]
fn soul_fysh_beckon_goes_to_draw_and_discard() {
    // A 12-card deck: 5 in hand, 7 in the draw pile when the first Beckon arrives.
    let mut sim = new_sim("BECKON", 0, &[(DEF, 0); 12]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::SoulFyshBoss));
    tough(&mut sim);
    sim.drain_events();
    sim.step(Action::EndTurn);
    // One Beckon was put into the draw pile (random position) and one into the discard pile during
    // the enemy turn; the player then drew five cards.
    let moved: Vec<PileType> = sim
        .drain_events()
        .iter()
        .filter_map(|ev| match ev {
            LogEvent::CardMoved { card, to, .. } if sim.g.card(*card).id == CardId::Beckon && *to != PileType::Hand => Some(*to),
            _ => None,
        })
        .collect();
    assert_eq!(moved, vec![PileType::Draw, PileType::Discard]);
    assert_eq!(count_cards(&sim, CardId::Beckon), 2);
    assert_eq!(pile_ids(&sim, PileType::Discard).iter().filter(|c| **c == CardId::Beckon).count(), 1);
}

// ------------------------------------------------------------------ terror eel + ShriekPower

#[test]
fn terror_eel_moves() {
    for (asc, max, shriek, crash, thrash) in [(0u8, 140, 70, 16, 3), (10, 150, 75, 18, 4)] {
        let mut sim = start_enc("EEL", asc, EncounterId::TerrorEelElite);
        let e = enemy(&sim, 0);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(power(&sim, e, PowerId::ShriekPower), shriek);
        for round in 0..8 {
            let v = vigor_bonus(&sim, e);
            let (mv, hits) = turn(&mut sim, e);
            if round % 2 == 0 {
                assert_eq!((mv, hits), ("CRASH_MOVE", vec![crash + v]), "round {round}");
            } else {
                assert_eq!((mv, hits), ("THRASH_MOVE", vec![thrash + v; 3]), "round {round}");
                assert!(power(&sim, e, PowerId::VigorPower) >= 6);
            }
        }
        assert_eq!(power(&sim, e, PowerId::ShriekPower), shriek, "untouched while HP stays high");
    }
}

#[test]
fn shriek_power_stuns_into_terror_at_the_hp_threshold() {
    for (asc, max, shriek, crash) in [(0u8, 140, 70, 16), (10, 150, 75, 18)] {
        let mut sim = start_enc("SHRIEK", asc, EncounterId::TerrorEelElite);
        let e = enemy(&sim, 0);
        // One point above the threshold: nothing.
        hurt(&mut sim, e, max - shriek - 1);
        assert_eq!(hp(&sim, e), shriek + 1);
        assert_eq!(power(&sim, e, PowerId::ShriekPower), shriek);
        assert_eq!(next_move(&sim, e), "CRASH_MOVE");
        // Fully blocked damage at the threshold: nothing either.
        sim.g.creature_mut(e).hp = shriek;
        sim.g.creature_mut(e).block = 5;
        sim.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(5), ValueProp::UNPOWERED, None, None).map(|_| ()));
        assert_eq!(power(&sim, e, PowerId::ShriekPower), shriek);
        sim.g.creature_mut(e).hp = shriek + 1;
        hurt(&mut sim, e, 1);
        assert_eq!(hp(&sim, e), shriek);
        assert!(!sim.g.has_power(e, PowerId::ShriekPower));
        assert_eq!(turn(&mut sim, e), ("STUNNED", vec![]));
        assert_eq!(turn(&mut sim, e), ("TERROR_MOVE", vec![]));
        assert_eq!(power(&sim, P, PowerId::VulnerablePower), 99);
        // Back to the cycle, now against a Vulnerable player: 16 * 1.5 = 24, 18 * 1.5 = 27.
        assert_eq!(turn(&mut sim, e), ("CRASH_MOVE", vec![crash * 3 / 2]));
        assert_eq!(turn(&mut sim, e).0, "THRASH_MOVE");
    }
}

// ------------------------------------------------------------------ toadpoles

#[test]
fn toadpole_moves() {
    assert_hp_range("TP", 0, MonsterId::Toadpole, 21, 25);
    assert_hp_range("TP", 10, MonsterId::Toadpole, 22, 26);
    for (asc, spit, whirl) in [(0u8, 3, 7), (10, 4, 8)] {
        let mut sim = start_enc("TOAD", asc, EncounterId::ToadpolesWeak);
        assert_eq!(monster_ids(&sim), vec![MonsterId::Toadpole; 2]);
        let (front, back) = (enemy(&sim, 0), enemy(&sim, 1));
        assert_eq!((mstate(&sim, front, 0), mstate(&sim, back, 0)), (1, 0));
        // Whirl -> Spiken -> Spike Spit; the front one starts on Spiken, the back one on Whirl.
        let cycle = ["WHIRL_MOVE", "SPIKEN_MOVE", "SPIKE_SPIT_MOVE"];
        for round in 0..7 {
            let t = turn_all(&mut sim);
            for (i, (c, mv, hits)) in t.iter().enumerate() {
                let offset = if *c == front { 1 } else { 0 };
                assert_eq!(*mv, cycle[(offset + round) % 3], "toadpole {i} round {round}");
                match *mv {
                    "WHIRL_MOVE" => assert_eq!(*hits, vec![whirl]),
                    "SPIKEN_MOVE" => {
                        assert!(hits.is_empty());
                        assert_eq!(power(&sim, *c, PowerId::ThornsPower), 2);
                    }
                    _ => {
                        assert_eq!(*hits, vec![spit; 3]);
                        assert_eq!(power(&sim, *c, PowerId::ThornsPower), 0, "Spike Spit spends the Thorns");
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ two-tailed rats

#[test]
fn two_tailed_rats_moves_and_backup() {
    for (asc, scratch, bite) in [(0u8, 8, 6), (10, 9, 7)] {
        let mut sim = start_enc("RATS", asc, EncounterId::TwoTailedRatsNormal);
        assert_eq!(monster_ids(&sim), vec![MonsterId::TwoTailedRat; 3]);
        let es = enemies(&sim);
        assert_eq!(es.iter().map(|e| sim.g.creature(*e).slot).collect::<Vec<_>>(), vec![2, 3, 4], "third, fourth, fifth");
        let mut rounds: Vec<Vec<&'static str>> = Vec::new();
        let mut ids: Vec<Vec<CreatureId>> = Vec::new();
        for _ in 0..8 {
            let frail_before = power(&sim, P, PowerId::FrailPower);
            let t = turn_all(&mut sim);
            for (_, mv, hits) in &t {
                match *mv {
                    "SCRATCH_MOVE" => assert_eq!(*hits, vec![scratch]),
                    "DISEASE_BITE_MOVE" => assert_eq!(*hits, vec![bite]),
                    "SCREECH_MOVE" | "CALL_FOR_BACKUP_MOVE" => assert!(hits.is_empty()),
                    other => panic!("unexpected move {other}"),
                }
            }
            if moves_of(&t).contains(&"SCREECH_MOVE") {
                assert!(power(&sim, P, PowerId::FrailPower) >= 1 && power(&sim, P, PowerId::FrailPower) + 1 >= frail_before);
            }
            ids.push(t.iter().map(|x| x.0).collect());
            rounds.push(moves_of(&t));
        }
        // Seed "RATS": the encounter rolls starter index 2 for the first rat.
        assert_eq!(
            rounds,
            vec![
                vec!["SCREECH_MOVE", "SCRATCH_MOVE", "DISEASE_BITE_MOVE"],
                vec!["SCRATCH_MOVE", "DISEASE_BITE_MOVE", "SCRATCH_MOVE"],
                vec!["CALL_FOR_BACKUP_MOVE", "SCRATCH_MOVE", "DISEASE_BITE_MOVE"],
                vec!["DISEASE_BITE_MOVE", "DISEASE_BITE_MOVE", "CALL_FOR_BACKUP_MOVE", "SCREECH_MOVE"],
                vec!["SCRATCH_MOVE", "SCREECH_MOVE", "SCRATCH_MOVE", "SCREECH_MOVE", "DISEASE_BITE_MOVE"],
                vec!["SCREECH_MOVE", "DISEASE_BITE_MOVE", "SCREECH_MOVE", "SCRATCH_MOVE", "SCRATCH_MOVE"],
                vec!["DISEASE_BITE_MOVE", "SCRATCH_MOVE", "DISEASE_BITE_MOVE", "DISEASE_BITE_MOVE", "DISEASE_BITE_MOVE"],
                vec!["SCRATCH_MOVE", "DISEASE_BITE_MOVE", "SCRATCH_MOVE", "SCRATCH_MOVE", "SCREECH_MOVE"],
            ]
        );
        // The first summon takes the last free slot ("second"), the next one "first"; enemies stay sorted by slot.
        assert_eq!(ids[3], vec![CreatureId(4), es[0], es[1], es[2]]);
        assert_eq!(ids[4], vec![CreatureId(5), CreatureId(4), es[0], es[1], es[2]]);
        assert_eq!(enemies(&sim).iter().map(|e| sim.g.creature(*e).slot).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);
        assert_eq!(monster_ids(&sim), vec![MonsterId::TwoTailedRat; 5]);
        // Every rat shares the highest call count: two calls happened.
        for e in enemies(&sim) {
            assert_eq!(mstate(&sim, e, 3), 2, "CallForBackupCount");
        }
    }
}

#[test]
fn two_tailed_rat_rules_hold_over_many_seeds() {
    for i in 0..25 {
        let mut sim = start_enc(&format!("RATR{i}"), 0, EncounterId::TwoTailedRatsNormal);
        let es = enemies(&sim);
        // The three starters are a rotation of Scratch, Disease Bite, Screech.
        let order = ["SCRATCH_MOVE", "DISEASE_BITE_MOVE", "SCREECH_MOVE"];
        let first = order.iter().position(|m| *m == next_move(&sim, es[0])).expect("a starter move");
        assert_eq!(mstate(&sim, es[0], 0), first as i32 + 1);
        for (k, e) in es.iter().enumerate() {
            assert_eq!(next_move(&sim, *e), order[(first + k) % 3]);
        }
        let mut history: Vec<(CreatureId, Vec<&'static str>)> = Vec::new();
        let mut calls = 0;
        for round in 0..12 {
            let before = enemies(&sim).len();
            let t = turn_all(&mut sim);
            let callers = t.iter().filter(|x| x.1 == "CALL_FOR_BACKUP_MOVE").count();
            assert!(callers <= 1, "two rats called for backup in the same turn: {t:?}");
            if callers == 1 {
                // Never before each rat has attacked twice, never more than three times, and only with a free slot.
                assert!(round >= 2, "{t:?}");
                calls += 1;
                assert_eq!(enemies(&sim).len(), before + 1);
            } else {
                assert_eq!(enemies(&sim).len(), before);
            }
            for (c, mv, _) in t {
                match history.iter_mut().find(|h| h.0 == c) {
                    Some(h) => h.1.push(mv),
                    None => history.push((c, vec![mv])),
                }
            }
        }
        assert!(calls <= 2, "only two slots are free");
        for (c, moves) in &history {
            assert!(moves.windows(2).all(|w| w[0] != w[1]), "{c:?} repeated a move: {moves:?}");
            assert!(moves.iter().filter(|m| **m == "CALL_FOR_BACKUP_MOVE").count() <= 1, "{c:?}: {moves:?}");
            // Screech has a cooldown of three moves.
            for (i, m) in moves.iter().enumerate() {
                if *m == "SCREECH_MOVE" {
                    assert!(moves[i + 1..].iter().take(3).all(|n| *n != "SCREECH_MOVE"), "{c:?}: {moves:?}");
                }
            }
        }
    }
}

#[test]
fn two_tailed_rat_without_an_encounter_never_calls_for_backup() {
    // StarterMoveIndex -1 (the default): the first move is already a random pick.
    let mut sim = start("LONERAT", 0, &[MonsterId::TwoTailedRat]);
    let e = enemy(&sim, 0);
    assert_hp_range("TR", 0, MonsterId::TwoTailedRat, 17, 21);
    assert_hp_range("TR", 10, MonsterId::TwoTailedRat, 18, 22);
    let moves: Vec<&str> = (0..12).map(|_| turn(&mut sim, e).0).collect();
    assert!(moves.iter().all(|m| *m != "CALL_FOR_BACKUP_MOVE"), "{moves:?}");
    assert!(moves.windows(2).all(|w| w[0] != w[1]), "{moves:?}");
    assert_eq!(monster_ids(&sim), vec![MonsterId::TwoTailedRat]);
}

// ------------------------------------------------------------------ waterfall giant + SteamEruptionPower

#[test]
fn waterfall_giant_moves() {
    for (asc, max, heal, pressurize, stomp, ram, up, gun) in [(0u8, 240, 10, 15, 15, 10, 13, 20), (10, 250, 15, 20, 16, 11, 14, 23)] {
        let mut sim = start_enc("GIANT", asc, EncounterId::WaterfallGiantBoss);
        let e = enemy(&sim, 0);
        let steam = |sim: &Sim| power(sim, e, PowerId::SteamEruptionPower);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (max, max));
        assert_eq!(mstate(&sim, e, 0), gun, "CurrentPressureGunDamage starts at the base");
        assert_eq!(turn(&mut sim, e), ("PRESSURIZE_MOVE", vec![]));
        assert_eq!(steam(&sim), pressurize);
        assert_eq!(turn(&mut sim, e), ("STOMP_MOVE", vec![stomp]));
        assert_eq!(power(&sim, P, PowerId::WeakPower), 1);
        assert_eq!(steam(&sim), pressurize + 3);
        assert_eq!(turn(&mut sim, e), ("RAM_MOVE", vec![ram]));
        hurt(&mut sim, e, 40);
        assert_eq!(turn(&mut sim, e), ("SIPHON_MOVE", vec![]));
        assert_eq!(hp(&sim, e), max - 40 + heal);
        assert_eq!(steam(&sim), pressurize + 9);
        assert_eq!(turn(&mut sim, e), ("PRESSURE_GUN_MOVE", vec![gun]));
        assert_eq!(mstate(&sim, e, 0), gun + 5);
        assert_eq!(turn(&mut sim, e), ("PRESSURE_UP_MOVE", vec![up]));
        assert_eq!(steam(&sim), pressurize + 15);
        // Pressurize is not part of the loop.
        assert_eq!(
            seq(&mut sim, e, 6),
            s(&[("STOMP_MOVE", &[stomp]), ("RAM_MOVE", &[ram]), ("SIPHON_MOVE", &[]), ("PRESSURE_GUN_MOVE", &[gun + 5]), ("PRESSURE_UP_MOVE", &[up]), ("STOMP_MOVE", &[stomp])])
        );
        assert_eq!(steam(&sim), pressurize + 33);
        assert_eq!(strength(&sim, e), 0);
    }
}

#[test]
fn steam_eruption_makes_the_giant_blow_up_instead_of_dying() {
    for (asc, pressurize) in [(0u8, 15), (10, 20)] {
        let mut sim = start_enc("STEAM", asc, EncounterId::WaterfallGiantBoss);
        let e = enemy(&sim, 0);
        end_turns(&mut sim, 2);
        assert_eq!(power(&sim, e, PowerId::SteamEruptionPower), pressurize + 3);
        assert_eq!(next_move(&sim, e), "RAM_MOVE");
        kill(&mut sim, e);
        // Not dead, not removed, the combat goes on: it is about to blow.
        assert!(sim.in_combat());
        assert_eq!(enemies(&sim), vec![e]);
        assert_eq!((hp(&sim, e), max_hp(&sim, e)), (999_999_999, 999_999_999));
        assert_eq!(sim.g.creature(e).hp_display, HpDisplay::InfiniteWithoutNumbers);
        assert_eq!(mstate(&sim, e, 2), 1, "IsAboutToBlow");
        assert_eq!(power(&sim, e, PowerId::SteamEruptionPower), pressurize + 3, "kept through the death");
        assert_eq!(turn(&mut sim, e), ("ABOUT_TO_BLOW_MOVE", vec![]));
        assert!(!sim.g.has_power(e, PowerId::SteamEruptionPower));
        assert_eq!(mstate(&sim, e, 1), pressurize + 3, "SteamEruptionDamage");
        // The explosion deals the stored steam and ends the fight.
        let hp_before = player_hp(&sim);
        assert_eq!(turn(&mut sim, e), ("EXPLODE_MOVE", vec![pressurize + 3]));
        assert_eq!(player_hp(&sim), hp_before - (pressurize + 3));
        assert_eq!(sim.context(), Context::CombatOver { victory: true });
    }
}

#[test]
fn giant_killed_before_pressurizing_just_dies() {
    let mut sim = start_enc("NOSTEAM", 0, EncounterId::WaterfallGiantBoss);
    let e = enemy(&sim, 0);
    assert!(!sim.g.has_power(e, PowerId::SteamEruptionPower));
    kill(&mut sim, e);
    assert_eq!(sim.context(), Context::CombatOver { victory: true });
}

// ------------------------------------------------------------------ encounters

#[test]
fn every_encounter_spawns_its_monsters() {
    use MonsterId as M;
    let table: Vec<(EncounterId, Vec<MonsterId>)> = vec![
        (EncounterId::CorpseSlugsNormal, vec![M::CorpseSlug; 3]),
        (EncounterId::CorpseSlugsWeak, vec![M::CorpseSlug; 2]),
        (EncounterId::CultistsNormal, vec![M::CalcifiedCultist, M::DampCultist]),
        (EncounterId::FossilStalkerNormal, vec![M::FossilStalker]),
        (EncounterId::GremlinMercNormal, vec![M::GremlinMerc]),
        (EncounterId::HauntedShipNormal, vec![M::HauntedShip]),
        (EncounterId::LagavulinMatriarchBoss, vec![M::LagavulinMatriarch]),
        (EncounterId::LivingFogNormal, vec![M::LivingFog]),
        (EncounterId::PhantasmalGardenersElite, vec![M::PhantasmalGardener; 4]),
        (EncounterId::PunchConstructNormal, vec![M::PunchConstruct]),
        (EncounterId::SeapunkNormal, vec![M::CalcifiedCultist, M::Seapunk]),
        (EncounterId::SeapunkWeak, vec![M::Seapunk]),
        (EncounterId::SewerClamNormal, vec![M::SewerClam]),
        (EncounterId::SkulkingColonyElite, vec![M::SkulkingColony]),
        (EncounterId::SludgeSpinnerWeak, vec![M::SludgeSpinner]),
        (EncounterId::SoulFyshBoss, vec![M::SoulFysh]),
        (EncounterId::TerrorEelElite, vec![M::TerrorEel]),
        (EncounterId::ToadpolesWeak, vec![M::Toadpole; 2]),
        (EncounterId::TwoTailedRatsNormal, vec![M::TwoTailedRat; 3]),
        (EncounterId::WaterfallGiantBoss, vec![M::WaterfallGiant]),
    ];
    assert_eq!(table.len(), 20);
    for (enc, expect) in table {
        for asc in [0u8, 10] {
            let mut sim = start_enc("ENC", asc, enc);
            assert_eq!(monster_ids(&sim), expect, "{enc:?}");
            assert_eq!(sim.g.combat().encounter, Some(enc));
            assert_eq!(sim.context(), Context::CombatPlay);
            for e in enemies(&sim) {
                // Every monster has rolled a real move of its own graph.
                assert_ne!(next_move(&sim, e), "UNPORTED_MOVE");
            }
            // A few turns run without tripping anything.
            end_turns(&mut sim, 3);
            assert!(encounter_b(enc).ported());
        }
    }
}

#[test]
fn mixed_encounters_run_each_monster_on_its_own_script() {
    for (asc, strike, kick) in [(0u8, 9, 11), (10, 11, 13)] {
        let mut sim = start_enc("MIX", asc, EncounterId::SeapunkNormal);
        let (cultist, punk) = (enemy(&sim, 0), enemy(&sim, 1));
        assert_eq!(turn_all(&mut sim), vec![(cultist, "INCANTATION_MOVE", vec![]), (punk, "SEA_KICK_MOVE", vec![kick])]);
        let st = strength(&sim, cultist);
        assert_eq!(turn_all(&mut sim), vec![(cultist, "DARK_STRIKE_MOVE", vec![strike + st]), (punk, "SPINNING_KICK_MOVE", vec![2; 4])]);
        let mut sim = start_enc("MIX", asc, EncounterId::CultistsNormal);
        let (calcified, damp) = (enemy(&sim, 0), enemy(&sim, 1));
        assert_eq!(moves_of(&turn_all(&mut sim)), vec!["INCANTATION_MOVE", "INCANTATION_MOVE"]);
        assert_eq!(power(&sim, calcified, PowerId::RitualPower), 2);
        assert_eq!(power(&sim, damp, PowerId::RitualPower), if asc == 0 { 5 } else { 6 });
    }
}

#[test]
fn random_playouts_of_every_encounter_terminate_deterministically() {
    let encs = [
        EncounterId::CorpseSlugsNormal,
        EncounterId::CorpseSlugsWeak,
        EncounterId::CultistsNormal,
        EncounterId::FossilStalkerNormal,
        EncounterId::GremlinMercNormal,
        EncounterId::HauntedShipNormal,
        EncounterId::LagavulinMatriarchBoss,
        EncounterId::LivingFogNormal,
        EncounterId::PhantasmalGardenersElite,
        EncounterId::PunchConstructNormal,
        EncounterId::SeapunkNormal,
        EncounterId::SeapunkWeak,
        EncounterId::SewerClamNormal,
        EncounterId::SkulkingColonyElite,
        EncounterId::SludgeSpinnerWeak,
        EncounterId::SoulFyshBoss,
        EncounterId::TerrorEelElite,
        EncounterId::ToadpolesWeak,
        EncounterId::TwoTailedRatsNormal,
        EncounterId::WaterfallGiantBoss,
    ];
    for enc in encs {
        for i in 0..4 {
            let run = |hp: i32| {
                sts2::init();
                let mut spec = SandboxSpec::new(&format!("PLAY{i}"), CharacterId::Ironclad);
                spec.ascension = if i % 2 == 0 { 0 } else { 10 };
                spec.hp = Some(hp);
                spec.max_hp = Some(hp);
                let mut sim = Sim::sandbox(&spec);
                sim.start_combat(SandboxCombat::Encounter(enc));
                let steps = random_playout(&mut sim, 7 + i as u32, 20_000);
                (sim.state_hash(), steps, sim.context())
            };
            // A normal player (usually loses or wins quickly) and a durable one (fights to the end).
            for hp in [80, 5000] {
                let (a, b) = (run(hp), run(hp));
                assert_eq!(a, b, "{enc:?} seed {i}");
                assert!(matches!(a.2, Context::CombatOver { .. } | Context::GameOver), "{enc:?}: {:?}", a.2);
            }
        }
    }
}

// ------------------------------------------------------------------ intents

/// The announced intents as `(kind, damage, hits)`.
fn intents(sim: &Sim, e: CreatureId) -> Vec<(&'static str, i32, i32)> {
    use sts2::core::monster::Intent;
    sts2::core::monster::intents(&sim.g, e)
        .iter()
        .map(|i| match i {
            Intent::SingleAttack(a) => ("attack", a.get(&sim.g, e), 1),
            Intent::MultiAttack(a, n) => ("attack", a.get(&sim.g, e), n.get(&sim.g, e)),
            Intent::DeathBlow(a) => ("deathblow", a.get(&sim.g, e), 1),
            Intent::Buff => ("buff", 0, 0),
            Intent::Debuff => ("debuff", 0, 0),
            Intent::Defend => ("defend", 0, 0),
            Intent::Status(n) => ("status", n.get(&sim.g, e), 0),
            Intent::Summon => ("summon", 0, 0),
            Intent::Stun => ("stun", 0, 0),
            Intent::Sleep => ("sleep", 0, 0),
            Intent::Heal => ("heal", 0, 0),
            Intent::CardDebuff => ("carddebuff", 0, 0),
            Intent::Escape => ("escape", 0, 0),
            Intent::Hidden => ("hidden", 0, 0),
            Intent::Unknown => ("unknown", 0, 0),
        })
        .collect()
}

#[test]
fn intents_match_the_csharp_move_states() {
    // Waterfall Giant: the Pressure Gun and Explode intents are computed from instance fields.
    let mut sim = start_enc("INTENT", 10, EncounterId::WaterfallGiantBoss);
    let e = enemy(&sim, 0);
    assert_eq!(intents(&sim, e), vec![("buff", 0, 0)]);
    sim.step(Action::EndTurn);
    assert_eq!(intents(&sim, e), vec![("attack", 16, 1), ("debuff", 0, 0), ("buff", 0, 0)]);
    end_turns(&mut sim, 2);
    assert_eq!(intents(&sim, e), vec![("heal", 0, 0), ("buff", 0, 0)]);
    sim.step(Action::EndTurn);
    assert_eq!(intents(&sim, e), vec![("attack", 23, 1), ("buff", 0, 0)]);
    end_turns(&mut sim, 5);
    assert_eq!(next_move(&sim, e), "PRESSURE_GUN_MOVE");
    assert_eq!(intents(&sim, e), vec![("attack", 28, 1), ("buff", 0, 0)]);
    let steam = power(&sim, e, PowerId::SteamEruptionPower);
    kill(&mut sim, e);
    assert_eq!(intents(&sim, e), vec![("stun", 0, 0)]);
    sim.step(Action::EndTurn);
    assert_eq!(intents(&sim, e), vec![("deathblow", steam, 1)]);

    // A sample of the fixed ones, at ascension 0.
    let sim = start("INTENT", 0, &[MonsterId::CorpseSlug]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("attack", 3, 2)]);
    let sim = start("INTENT", 0, &[MonsterId::HauntedShip]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("debuff", 0, 0), ("status", 5, 0)]);
    let sim = start("INTENT", 0, &[MonsterId::GasBomb, DUMMY]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("deathblow", 8, 1)]);
    let sim = start("INTENT", 0, &[MonsterId::LagavulinMatriarch]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("sleep", 0, 0)]);
    let sim = start("INTENT", 0, &[MonsterId::LivingFog]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("attack", 8, 1), ("carddebuff", 0, 0)]);
    let sim = start("INTENT", 0, &[MonsterId::SoulFysh]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("status", 2, 0)]);
    let sim = start("INTENT", 0, &[MonsterId::FatGremlin, DUMMY]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("stun", 0, 0)]);
    let mut sim = start("INTENT", 0, &[MonsterId::FatGremlin, DUMMY]);
    sim.step(Action::EndTurn);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("escape", 0, 0)]);
    let sim = start("INTENT", 10, &[MonsterId::GremlinMerc]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("attack", 8, 2)]);
    let sim = start("INTENT", 10, &[MonsterId::Seapunk]);
    assert_eq!(intents(&sim, enemy(&sim, 0)), vec![("attack", 13, 1)]);
    assert!(sts2::core::monster::intends_to_attack(&sim.g, enemy(&sim, 0)));
}
