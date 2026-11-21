//! Package `monsters-overgrowth`: monsters, encounters and monster powers of the Overgrowth act.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::dotnet::Rng;
use sts2::core::monster::{self, Intent};
use sts2::core::prelude::{combat, CreatureCmd, Dec, PowerCmd};
use sts2::core::registry::{monster_b, power_b};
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

fn tank(seed: &str, asc: u8) -> Sim {
    tank_with(seed, asc, &[(DEF, 0); 5])
}

fn solo_seed(seed: &str, m: MonsterId, asc: u8) -> Sim {
    let mut s = tank(seed, asc);
    fight(&mut s, &[m]);
    s
}

fn solo(m: MonsterId, asc: u8) -> Sim {
    solo_seed("OG", m, asc)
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

/// `amount * 1.5` truncated when the player is Vulnerable.
fn vs_player(sim: &Sim, amount: i32) -> i32 {
    if sim.g.has_power(P, PowerId::VulnerablePower) {
        amount * 3 / 2
    } else {
        amount
    }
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

// ------------------------------------------------------------------ Ruby Raiders

#[test]
fn assassin_ruby_raider_killshots_every_turn() {
    for (asc, dmg, hp_range) in [(0, 10, 18..=23), (10, 11, 19..=24)] {
        let mut s = solo(MonsterId::AssassinRubyRaider, asc);
        assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
        assert_eq!(single_attack(&s, enemy(&s, 0)), Some(dmg));
        assert_eq!(observe(&mut s, 0, 6), vec![("KILLSHOT_MOVE", dmg); 6]);
    }
}

#[test]
fn axe_ruby_raider_swings_twice_then_big_swing() {
    for (asc, swing, big, hp_range) in [(0, 5, 12, 20..=22), (10, 6, 13, 21..=23)] {
        let mut s = solo(MonsterId::AxeRubyRaider, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(observe(&mut s, 0, 1), vec![("SWING_1", swing)]);
        assert_eq!(block(&s, en), swing, "SwingBlock equals SwingDamage");
        assert_eq!(observe(&mut s, 0, 5), vec![("SWING_2", swing), ("BIG_SWING", big), ("SWING_1", swing), ("SWING_2", swing), ("BIG_SWING", big)]);
        assert_eq!(block(&s, en), 0, "block from the last swing expired at its turn start");
    }
}

#[test]
fn brute_ruby_raider_alternates_beat_and_roar() {
    for (asc, beat, hp_range) in [(0, 7, 30..=33), (10, 8, 31..=34)] {
        let mut s = solo(MonsterId::BruteRubyRaider, asc);
        assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("BEAT_MOVE", beat), ("ROAR_MOVE", 0), ("BEAT_MOVE", beat + 3), ("ROAR_MOVE", 0), ("BEAT_MOVE", beat + 6), ("ROAR_MOVE", 0)]
        );
        assert_eq!(strength(&s, enemy(&s, 0)), 9);
    }
}

#[test]
fn crossbow_ruby_raider_reloads_then_fires() {
    for (asc, fire, hp_range) in [(0, 14, 18..=21), (10, 16, 19..=22)] {
        let mut s = solo(MonsterId::CrossbowRubyRaider, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(observe(&mut s, 0, 1), vec![("RELOAD_MOVE", 0)]);
        assert_eq!(block(&s, en), 3);
        assert_eq!(observe(&mut s, 0, 5), vec![("FIRE_MOVE", fire), ("RELOAD_MOVE", 0), ("FIRE_MOVE", fire), ("RELOAD_MOVE", 0), ("FIRE_MOVE", fire)]);
    }
}

#[test]
fn tracker_ruby_raider_tracks_then_sends_hounds() {
    for (asc, hits, hp_range) in [(0, 8, 21..=25), (10, 9, 22..=26)] {
        let mut s = solo(MonsterId::TrackerRubyRaider, asc);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(observe(&mut s, 0, 1), vec![("TRACK_MOVE", 0)]);
        assert_eq!(power(&s, P, PowerId::FrailPower), 2);
        assert!(matches!(monster::intents(&s.g, en)[..], [Intent::MultiAttack(d, n)] if d.get(&s.g, en) == 1 && n.get(&s.g, en) == hits));
        assert_eq!(observe(&mut s, 0, 5), vec![("HOUNDS_MOVE", hits); 5]);
    }
}

#[test]
fn ruby_raiders_normal_picks_three_distinct_raiders() {
    let all = [
        MonsterId::AxeRubyRaider,
        MonsterId::AssassinRubyRaider,
        MonsterId::BruteRubyRaider,
        MonsterId::CrossbowRubyRaider,
        MonsterId::TrackerRubyRaider,
    ];
    for i in 0..12 {
        let s = encounter(&format!("RR{i}"), EncounterId::RubyRaidersNormal, 0);
        let ids = monster_ids(&s);
        // Three `NextItem` draws over the raiders not picked yet (dictionary order).
        let mut rng = encounter_rng(&s, EncounterId::RubyRaidersNormal);
        let mut left = all.to_vec();
        let mut expected = Vec::new();
        for _ in 0..3 {
            let pick = rng.next_item(&left).unwrap();
            left.retain(|m| *m != pick);
            expected.push(pick);
        }
        assert_eq!(ids, expected);
        assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
    }
}

// ------------------------------------------------------------------ elites

#[test]
fn bygone_effigy_sleeps_wakes_then_slashes() {
    for (asc, slash, max_hp) in [(0, 13, 127), (10, 15, 132)] {
        let mut s = encounter("OG", EncounterId::BygoneEffigyElite, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::BygoneEffigy]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::SlowPower), 1);
        assert!(matches!(monster::intents(&s.g, en)[..], [Intent::Sleep]));
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("SLEEP_MOVE", 0), ("WAKE_MOVE", 0), ("SLASHES_MOVE", slash + 10), ("SLASHES_MOVE", slash + 10), ("SLASHES_MOVE", slash + 10), ("SLASHES_MOVE", slash + 10)]
        );
        assert_eq!(strength(&s, en), 10);
    }
}

#[test]
fn slow_power_scales_damage_with_cards_played_this_turn() {
    let mut s = tank_with("OG", 0, &[(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)]);
    fight(&mut s, &[MonsterId::BygoneEffigy]);
    let en = enemy(&s, 0);
    let slow = s.g.get_power(en, PowerId::SlowPower).unwrap();
    s.with_cx(|cx| {
        cx.combat_mut().pcs[0].energy = 10;
        Ok(())
    });
    let h = hp(&s, en);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(hp(&s, en), h - 6, "no card finished before the first attack");
    play(&mut s, DEF, None);
    assert_eq!(power_b(PowerId::SlowPower).display_amount(&s.g, slow), 20);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(hp(&s, en), h - 6 - 7, "6 * 1.2 = 7.2");
    play(&mut s, DEF, None);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(hp(&s, en), h - 6 - 7 - 8, "6 * 1.4 = 8.4");
    // Unpowered damage is not scaled.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, en, Dec::from_i32(10), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert_eq!(hp(&s, en), h - 6 - 7 - 8 - 10);
    // The count resets when the owner's side starts its turn.
    end_turns(&mut s, 1);
    assert_eq!(power_b(PowerId::SlowPower).display_amount(&s.g, slow), 0);
    assert_eq!(power(&s, en, PowerId::SlowPower), 1);
}

#[test]
fn byrdonis_swoops_and_pecks_with_growing_strength() {
    for (asc, swoop, peck, hp_range) in [(0, 17, 3, 81..=84), (10, 19, 4, 90..=90)] {
        let mut s = encounter("OG", EncounterId::ByrdonisElite, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::Byrdonis]);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(power(&s, en, PowerId::TerritorialPower), 1);
        // Territorial: +1 Strength at the end of each of its turns.
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![
                ("SWOOP_MOVE", swoop),
                ("PECK_MOVE", 3 * (peck + 1)),
                ("SWOOP_MOVE", swoop + 2),
                ("PECK_MOVE", 3 * (peck + 3)),
                ("SWOOP_MOVE", swoop + 4),
                ("PECK_MOVE", 3 * (peck + 5))
            ]
        );
        assert_eq!(strength(&s, en), 6);
    }
}

#[test]
fn phrog_parasite_infects_and_lashes() {
    for (asc, lash, hp_range) in [(0, 4, 61..=64), (10, 5, 66..=68)] {
        let mut s = encounter("OG", EncounterId::PhrogParasiteElite, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::PhrogParasite]);
        let en = enemy(&s, 0);
        assert_eq!(slot(&s, en), Some("phrog"));
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(power(&s, en, PowerId::InfestedPower), 4);
        // HP lost per turn also includes end-of-turn damage from Infection cards left in hand, so the
        // lash is a lower bound after the first infect.
        let seen = observe(&mut s, 0, 6);
        assert_eq!(seen.iter().map(|x| x.0).collect::<Vec<_>>(), vec!["INFECT_MOVE", "LASH_MOVE", "INFECT_MOVE", "LASH_MOVE", "INFECT_MOVE", "LASH_MOVE"]);
        assert_eq!(seen[0].1, 0);
        for t in [1, 3, 5] {
            assert!(seen[t].1 >= 4 * lash, "{seen:?}");
        }
        assert_eq!(count_all(&s, CardId::Infection), 9);
    }
}

#[test]
fn infested_spawns_four_stunned_wrigglers_on_death() {
    for (asc, bite) in [(0, 6), (10, 7)] {
        let mut s = encounter("OG", EncounterId::PhrogParasiteElite, asc);
        let phrog = enemy(&s, 0);
        hit(&mut s, phrog, 999);
        assert!(s.in_combat(), "the combat goes on");
        assert_eq!(monster_ids(&s), vec![MonsterId::Wriggler; 4]);
        let ws: Vec<CreatureId> = s.g.combat().enemies.clone();
        for (i, w) in ws.iter().enumerate() {
            assert_eq!(slot(&s, *w), Some(["wriggler1", "wriggler2", "wriggler3", "wriggler4"][i]));
            assert_eq!(s.g.monster(*w).state[0], 1, "StartStunned");
            assert!(matches!(monster::intents(&s.g, *w)[..], [Intent::Stun]));
        }
        assert_eq!(moves(&s), vec!["SPAWNED_MOVE"; 4]);
        // They do nothing on the turn they spawn, then start by slot: 1 and 3 bite, 2 and 4 wriggle.
        let before = player_hp(&s);
        end_turns(&mut s, 1);
        assert_eq!(player_hp(&s), before);
        if moves(&s) == vec!["SPAWNED_MOVE"; 4] {
            // Spawned mid-turn: the stunned move is performed on their first real turn.
            end_turns(&mut s, 1);
            assert_eq!(player_hp(&s), before);
        }
        assert_eq!(moves(&s), vec!["NASTY_BITE_MOVE", "WRIGGLE_MOVE", "NASTY_BITE_MOVE", "WRIGGLE_MOVE"]);
        end_turns(&mut s, 1);
        assert_eq!(player_hp(&s), before - 2 * bite);
        assert_eq!(strength(&s, ws[1]), 2);
        assert_eq!(count_all(&s, CardId::Infection), 2);
        end_turns(&mut s, 1);
        // Plus whatever the two Infections dealt if they were in hand at turn end.
        assert!(player_hp(&s) <= before - 2 * bite - 2 * (bite + 2));
        // Killing the wrigglers ends the combat.
        for w in ws {
            hit(&mut s, w, 999);
        }
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

// ------------------------------------------------------------------ bosses

#[test]
fn ceremonial_beast_stamps_then_plows() {
    for (asc, plow, amount, max_hp) in [(0, 18, 150, 252), (10, 20, 160, 262)] {
        let mut s = encounter("OG", EncounterId::CeremonialBeastBoss, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::CeremonialBeast]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert!(!monster_b(MonsterId::CeremonialBeast).should_disappear_from_doom());
        assert_eq!(observe(&mut s, 0, 1), vec![("STAMP_MOVE", 0)]);
        assert_eq!(power(&s, en, PowerId::PlowPower), amount);
        assert_eq!(
            observe(&mut s, 0, 5),
            vec![("PLOW_MOVE", plow), ("PLOW_MOVE", plow + 2), ("PLOW_MOVE", plow + 4), ("PLOW_MOVE", plow + 6), ("PLOW_MOVE", plow + 8)]
        );
        assert_eq!(strength(&s, en), 10);
    }
}

#[test]
fn breaking_plow_stuns_the_beast_into_its_second_phase() {
    for (asc, stomp, crush, crush_str, amount, max_hp) in [(0, 15, 17, 3, 150, 252), (10, 17, 19, 4, 160, 262)] {
        let mut s = solo(MonsterId::CeremonialBeast, asc);
        let en = enemy(&s, 0);
        end_turns(&mut s, 2);
        assert_eq!(strength(&s, en), 2);
        apply_power(&mut s, en, PowerId::SetupStrikePower, 3);
        assert!(strength(&s, en) > 2, "temporary Strength");
        // Not low enough yet.
        hit(&mut s, en, max_hp - amount - 1);
        assert_eq!(power(&s, en, PowerId::PlowPower), amount);
        assert_eq!(next_move(&s, en), "PLOW_MOVE");
        hit(&mut s, en, 1);
        assert_eq!(hp(&s, en), amount);
        assert!(!s.g.has_power(en, PowerId::PlowPower));
        assert!(!s.g.has_power(en, PowerId::StrengthPower));
        assert!(!s.g.has_power(en, PowerId::SetupStrikePower));
        assert!(monster::is_stunned(&s.g, en));
        assert_eq!(s.g.monster(en).state[0], 1, "IsInSecondPhase");
        assert_eq!(
            observe(&mut s, 0, 7),
            vec![
                ("STUNNED", 0),
                ("BEAST_CRY_MOVE", 0),
                ("STOMP_MOVE", stomp),
                ("CRUSH_MOVE", crush),
                ("BEAST_CRY_MOVE", 0),
                ("STOMP_MOVE", stomp + crush_str),
                ("CRUSH_MOVE", crush + crush_str)
            ]
        );
        assert_eq!(strength(&s, en), 2 * crush_str);
    }
}

#[test]
fn beast_cry_applies_ringing() {
    let mut s = solo(MonsterId::CeremonialBeast, 0);
    let en = enemy(&s, 0);
    end_turns(&mut s, 1);
    hit(&mut s, en, 200);
    end_turns(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::RingingPower), 1);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::RingingPower), "gone at the end of the player's turn");
}

#[test]
fn plow_on_another_monster_uses_the_plain_stun() {
    let mut s = solo(MonsterId::BruteRubyRaider, 0);
    let en = enemy(&s, 0);
    apply_power(&mut s, en, PowerId::StrengthPower, 4);
    let h = hp(&s, en);
    s.with_cx(|cx| PowerCmd::apply(cx, PowerId::PlowPower, en, Dec::from_i32(h - 1), Some(en), None).map(|_| ()));
    // Blocked or zero damage does nothing.
    s.with_cx(|cx| CreatureCmd::gain_block(cx, en, Dec::from_i32(5), ValueProp::UNPOWERED, None).map(|_| ()));
    hit(&mut s, en, 5);
    assert_eq!(power(&s, en, PowerId::PlowPower), h - 1);
    hit(&mut s, en, 1);
    assert!(!s.g.has_power(en, PowerId::PlowPower));
    assert!(!s.g.has_power(en, PowerId::StrengthPower));
    assert!(monster::is_stunned(&s.g, en));
    // The plain stun resumes at the last logged move.
    assert_eq!(observe(&mut s, 0, 3), vec![("STUNNED", 0), ("BEAT_MOVE", 7), ("ROAR_MOVE", 0)]);
}

#[test]
fn vantom_cycles_its_four_moves() {
    for (asc, blot, lance, dismember, slippery, max_hp) in [(0, 7, 6, 26, 8, 173), (10, 8, 7, 30, 9, 183)] {
        let mut s = encounter("OG", EncounterId::VantomBoss, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::Vantom]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        assert_eq!(power(&s, en, PowerId::SlipperyPower), slippery);
        assert!(!monster_b(MonsterId::Vantom).should_disappear_from_doom());
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![
                ("INK_BLOT_MOVE", blot),
                ("INKY_LANCE_MOVE", 2 * lance),
                ("DISMEMBER_MOVE", dismember),
                ("PREPARE_MOVE", 0),
                ("INK_BLOT_MOVE", blot + 2),
                ("INKY_LANCE_MOVE", 2 * (lance + 2))
            ]
        );
        assert_eq!(count_all(&s, CardId::Wound), 3);
        assert_eq!(strength(&s, en), 2);
    }
}

#[test]
fn slippery_caps_hp_loss_at_one_per_hit() {
    let mut s = solo(MonsterId::Vantom, 0);
    let en = enemy(&s, 0);
    let h = hp(&s, en);
    hit(&mut s, en, 50);
    assert_eq!(hp(&s, en), h - 1);
    assert_eq!(power(&s, en, PowerId::SlipperyPower), 7);
    // Fully blocked hits do not use a charge.
    s.with_cx(|cx| CreatureCmd::gain_block(cx, en, Dec::from_i32(5), ValueProp::UNPOWERED, None).map(|_| ()));
    hit(&mut s, en, 5);
    assert_eq!(power(&s, en, PowerId::SlipperyPower), 7);
    for _ in 0..7 {
        hit(&mut s, en, 50);
    }
    assert_eq!(hp(&s, en), h - 8);
    assert!(!s.g.has_power(en, PowerId::SlipperyPower));
    hit(&mut s, en, 50);
    assert_eq!(hp(&s, en), h - 58);
}

#[test]
fn the_kin_boss_followers_and_priest() {
    let expected: [(u8, [i32; 6], [i32; 3]); 2] = [(0, [13, 19, 17, 7, 27, 22], [58, 58, 190]), (10, [14, 21, 19, 8, 33, 28], [62, 62, 199])];
    for (asc, lost, min_hp) in expected {
        let mut s = encounter("OG", EncounterId::TheKinBoss, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::KinFollower, MonsterId::KinFollower, MonsterId::KinPriest]);
        let es: Vec<CreatureId> = s.g.combat().enemies.clone();
        assert_eq!(es.iter().map(|c| slot(&s, *c).unwrap()).collect::<Vec<_>>(), vec!["slot1", "slot2", "leaderSlot"]);
        for i in 0..3 {
            assert!((min_hp[i]..=min_hp[i] + 1).contains(&hp(&s, es[i])), "hp of enemy {i}");
        }
        assert_eq!(s.g.monster(es[0]).state[0], 1, "StartsWithDance");
        assert_eq!(power(&s, es[0], PowerId::MinionPower), 1);
        assert_eq!(power(&s, es[1], PowerId::MinionPower), 1);
        assert!(!s.g.has_power(es[2], PowerId::MinionPower));
        let cycle_f = ["QUICK_SLASH_MOVE", "BOOMERANG_MOVE", "POWER_DANCE_MOVE"];
        let cycle_p = ["ORB_OF_FRAILTY_MOVE", "ORB_OF_WEAKNESS_MOVE", "BEAM_MOVE", "RITUAL_MOVE"];
        for turn in 0..6 {
            assert_eq!(moves(&s), vec![cycle_f[(turn + 2) % 3], cycle_f[turn % 3], cycle_p[turn % 4]], "turn {turn}");
            let before = player_hp(&s);
            s.step(Action::EndTurn);
            assert_eq!(before - player_hp(&s), lost[turn], "damage on turn {turn}");
            if turn == 0 {
                assert_eq!(power(&s, P, PowerId::FrailPower), 1, "Orb of Frailty");
            }
            if turn == 1 {
                assert_eq!(power(&s, P, PowerId::WeakPower), 1, "Orb of Weakness");
            }
        }
        // Killing the priest kills the followers (minions).
        hit(&mut s, es[2], 999);
        assert_eq!(s.context(), Context::CombatOver { victory: true });
    }
}

// ------------------------------------------------------------------ normal monsters with fixed cycles

#[test]
fn cubex_construct_charges_blasts_and_expels() {
    for (asc, blast, expel, max_hp) in [(0, 7, 5, 65), (10, 8, 6, 70)] {
        let mut s = encounter("OG", EncounterId::CubexConstructNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::CubexConstruct]);
        let en = enemy(&s, 0);
        assert_eq!(hp(&s, en), max_hp);
        // `AfterAddedToRoom` runs before the combat is in progress, where `CreatureCmd.GainBlock` is a no-op
        // (`IsOverOrEnding`), so a Cubex Construct that starts the fight has no block.
        assert_eq!(block(&s, en), 0);
        assert_eq!(power(&s, en, PowerId::ArtifactPower), 1);
        // One that joins a running combat gets its 13 block.
        let late = s.with_cx(|cx| CreatureCmd::add(cx, MonsterId::CubexConstruct, None));
        assert_eq!(block(&s, late), 13);
        assert_eq!(power(&s, late, PowerId::ArtifactPower), 1);
        hit(&mut s, late, 999);
        assert_eq!(
            observe(&mut s, 0, 7),
            vec![
                ("CHARGE_UP_MOVE", 0),
                ("REPEATER_BLAST_MOVE", blast + 2),
                ("REPEATER_BLAST_MOVE_2", blast + 4),
                ("EXPEL_MOVE", 2 * (expel + 6)),
                ("REPEATER_BLAST_MOVE", blast + 6),
                ("REPEATER_BLAST_MOVE_2", blast + 8),
                ("EXPEL_MOVE", 2 * (expel + 10))
            ]
        );
    }
}

#[test]
fn fuzzy_wurm_crawler_goops_and_inhales() {
    for (asc, goop, hp_range) in [(0, 4, 55..=57), (10, 6, 58..=59)] {
        let mut s = encounter("OG", EncounterId::FuzzyWurmCrawlerWeak, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::FuzzyWurmCrawler]);
        assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
        assert!(EncounterId::FuzzyWurmCrawlerWeak.def().is_weak);
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("FIRST_ACID_GOOP", goop), ("INHALE", 0), ("ACID_GOOP", goop + 7), ("FIRST_ACID_GOOP", goop + 7), ("INHALE", 0), ("ACID_GOOP", goop + 14)]
        );
    }
}

#[test]
fn shrinker_beetle_shrinks_then_chomps_and_stomps() {
    for (asc, chomp, stomp, hp_range) in [(0, 7, 13, 38..=40), (10, 8, 14, 40..=42)] {
        let mut s = encounter("OG", EncounterId::ShrinkerBeetleWeak, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::ShrinkerBeetle]);
        let en = enemy(&s, 0);
        assert!(hp_range.contains(&hp(&s, en)));
        assert_eq!(observe(&mut s, 0, 1), vec![("SHRINKER_MOVE", 0)]);
        assert_eq!(power(&s, P, PowerId::ShrinkPower), -1);
        assert_eq!(observe(&mut s, 0, 5), vec![("CHOMP_MOVE", chomp), ("STOMP_MOVE", stomp), ("CHOMP_MOVE", chomp), ("STOMP_MOVE", stomp), ("CHOMP_MOVE", chomp)]);
        assert_eq!(power(&s, P, PowerId::ShrinkPower), -1, "infinite until the beetle dies");
        hit(&mut s, en, 999);
        assert!(!s.g.has_power(P, PowerId::ShrinkPower));
    }
}

#[test]
fn overgrowth_crawlers_pairs_a_beetle_with_a_wurm() {
    for (asc, first) in [(0, 4), (10, 6)] {
        let mut s = encounter("OG", EncounterId::OvergrowthCrawlers, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::ShrinkerBeetle, MonsterId::FuzzyWurmCrawler]);
        assert_eq!(moves(&s), vec!["SHRINKER_MOVE", "FIRST_ACID_GOOP"]);
        assert_eq!(observe(&mut s, 0, 1), vec![("SHRINKER_MOVE", first)]);
    }
}

#[test]
fn snapping_jaxfruit_grows_stronger_every_turn() {
    for (asc, dmg, hp_range) in [(0, 3, 31..=33), (10, 4, 34..=36)] {
        let mut s = solo(MonsterId::SnappingJaxfruit, asc);
        assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
        let lost: Vec<i32> = observe(&mut s, 0, 6).into_iter().map(|(m, d)| {
            assert_eq!(m, "ENERGY_ORB_MOVE");
            d
        }).collect();
        assert_eq!(lost, vec![dmg, dmg + 2, dmg + 4, dmg + 6, dmg + 8, dmg + 10]);
    }
}

#[test]
fn vine_shambler_swipes_grasps_and_chomps() {
    for (asc, vines, swipe, chomp, max_hp) in [(0, 8, 6, 16, 61), (10, 9, 7, 18, 64)] {
        let mut s = encounter("OG", EncounterId::VineShamblerNormal, asc);
        assert_eq!(monster_ids(&s), vec![MonsterId::VineShambler]);
        assert_eq!(hp(&s, enemy(&s, 0)), max_hp);
        assert_eq!(observe(&mut s, 0, 2), vec![("SWIPE_MOVE", 2 * swipe), ("GRASPING_VINES_MOVE", vines)]);
        assert_eq!(power(&s, P, PowerId::TangledPower), 1);
        assert_eq!(observe(&mut s, 0, 4), vec![("CHOMP_MOVE", chomp), ("SWIPE_MOVE", 2 * swipe), ("GRASPING_VINES_MOVE", vines), ("CHOMP_MOVE", chomp)]);
    }
}

#[test]
fn leaf_slime_m_alternates_sticky_shot_and_clump_shot() {
    for (asc, clump, hp_range) in [(0, 8, 32..=35), (10, 9, 33..=36)] {
        let mut s = solo(MonsterId::LeafSlimeM, asc);
        assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
        assert_eq!(
            observe(&mut s, 0, 6),
            vec![("STICKY_SHOT", 0), ("CLUMP_SHOT", clump), ("STICKY_SHOT", 0), ("CLUMP_SHOT", clump), ("STICKY_SHOT", 0), ("CLUMP_SHOT", clump)]
        );
        assert_eq!(count_all(&s, CardId::Slimed), 6, "two per Sticky Shot");
    }
}

#[test]
fn twig_slime_s_tackles() {
    for (asc, tackle, hp_range) in [(0, 4, 7..=11), (10, 5, 8..=12)] {
        let mut s = solo(MonsterId::TwigSlimeS, asc);
        assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
        assert_eq!(observe(&mut s, 0, 6), vec![("TACKLE_MOVE", tackle); 6]);
    }
}

// ------------------------------------------------------------------ normal monsters with random branches

#[test]
fn leaf_slime_s_never_repeats_a_move() {
    for (asc, tackle, hp_range) in [(0, 3, 11..=15), (10, 4, 12..=16)] {
        let mut firsts = Vec::new();
        for i in 0..8 {
            let mut s = solo_seed(&format!("LS{i}"), MonsterId::LeafSlimeS, asc);
            assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
            let seq = observe(&mut s, 0, 6);
            firsts.push(seq[0].0);
            let mut goops = 0;
            for (k, (mv, lost)) in seq.iter().enumerate() {
                match *mv {
                    "TACKLE_MOVE" => assert_eq!(*lost, tackle),
                    "GOOP_MOVE" => {
                        assert_eq!(*lost, 0);
                        goops += 1;
                    }
                    other => panic!("unexpected move {other}"),
                }
                if k > 0 {
                    assert_ne!(seq[k - 1].0, *mv, "CannotRepeat");
                }
            }
            assert_eq!(goops, 3);
            assert_eq!(count_all(&s, CardId::Slimed), 3, "one per Goop");
        }
        assert!(firsts.contains(&"TACKLE_MOVE") && firsts.contains(&"GOOP_MOVE"), "the first move is random: {firsts:?}");
    }
}

#[test]
fn twig_slime_m_pounces_at_most_twice_in_a_row() {
    for (asc, pounce, hp_range) in [(0, 11, 26..=28), (10, 12, 27..=29)] {
        let mut longest = 0;
        for i in 0..8 {
            let mut s = solo_seed(&format!("TS{i}"), MonsterId::TwigSlimeM, asc);
            assert!(hp_range.contains(&hp(&s, enemy(&s, 0))));
            let seq = observe(&mut s, 0, 12);
            assert_eq!(seq[0], ("STICKY_SHOT_MOVE", 0), "the initial state");
            let mut run = 0;
            let mut stickies = 0;
            for (k, (mv, lost)) in seq.iter().enumerate() {
                match *mv {
                    "POKEY_POUNCE_MOVE" => {
                        assert_eq!(*lost, pounce);
                        run += 1;
                        assert!(run <= 2, "CanRepeatXTimes(2): {seq:?}");
                        longest = longest.max(run);
                    }
                    "STICKY_SHOT_MOVE" => {
                        assert_eq!(*lost, 0);
                        assert!(k == 0 || seq[k - 1].0 != "STICKY_SHOT_MOVE", "CannotRepeat: {seq:?}");
                        run = 0;
                        stickies += 1;
                    }
                    other => panic!("unexpected move {other}"),
                }
            }
            assert_eq!(count_all(&s, CardId::Slimed), stickies, "one per Sticky Shot");
        }
        assert_eq!(longest, 2);
    }
}

#[test]
fn mawler_claws_first_and_roars_once() {
    for (asc, rip, claw, max_hp) in [(0, 14, 4, 72), (10, 16, 5, 76)] {
        let mut roared = 0;
        for i in 0..8 {
            let mut s = encounter(&format!("MW{i}"), EncounterId::MawlerNormal, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::Mawler]);
            let en = enemy(&s, 0);
            assert_eq!(hp(&s, en), max_hp);
            let mut seq: Vec<&'static str> = Vec::new();
            for _ in 0..12 {
                let mv = next_move(&s, en);
                let expected = match mv {
                    "RIP_AND_TEAR_MOVE" => vs_player(&s, rip),
                    "CLAW_MOVE" => 2 * vs_player(&s, claw),
                    "ROAR_MOVE" => 0,
                    other => panic!("unexpected move {other}"),
                };
                let before = player_hp(&s);
                s.step(Action::EndTurn);
                assert_eq!(before - player_hp(&s), expected, "{mv} after {seq:?}");
                if mv == "ROAR_MOVE" {
                    assert_eq!(power(&s, P, PowerId::VulnerablePower), 3);
                }
                if let Some(prev) = seq.last() {
                    assert_ne!(*prev, mv, "no move repeats");
                }
                seq.push(mv);
            }
            assert_eq!(seq[0], "CLAW_MOVE", "the initial state");
            let roars = seq.iter().filter(|m| **m == "ROAR_MOVE").count();
            assert!(roars <= 1, "UseOnlyOnce: {seq:?}");
            roared += roars;
        }
        assert!(roared > 0);
    }
}

#[test]
fn flyconid_respects_cooldowns() {
    for (asc, smash, spore, hp_range) in [(0, 11, 8, 47..=49), (10, 12, 9, 51..=53)] {
        let mut seen: Vec<&'static str> = Vec::new();
        let mut dead_ends = 0;
        for i in 0..8 {
            let mut s = solo_seed(&format!("FL{i}"), MonsterId::Flyconid, asc);
            let en = enemy(&s, 0);
            assert!(hp_range.contains(&hp(&s, en)));
            let mut seq: Vec<&'static str> = Vec::new();
            for _ in 0..14 {
                let mv = next_move(&s, en);
                let expected = match mv {
                    "VULNERABLE_SPORES_MOVE" => 0,
                    "FRAIL_SPORES_MOVE" => vs_player(&s, spore),
                    "SMASH_MOVE" => vs_player(&s, smash),
                    other => panic!("unexpected move {other}"),
                };
                let before = player_hp(&s);
                s.step(Action::EndTurn);
                assert_eq!(before - player_hp(&s), expected, "{mv} after {seq:?}");
                // Branch weights: Vulnerable Spores has a cooldown of 3 moves, Frail Spores of 2, Smash cannot repeat.
                let vulnerable_ok = !seq.iter().rev().take(3).any(|m| *m == "VULNERABLE_SPORES_MOVE");
                let frail_ok = !seq.iter().rev().take(2).any(|m| *m == "FRAIL_SPORES_MOVE");
                let smash_ok = seq.last() != Some(&"SMASH_MOVE");
                if seq.is_empty() {
                    assert_ne!(mv, "VULNERABLE_SPORES_MOVE", "INITIAL has no Vulnerable Spores branch");
                } else if !vulnerable_ok && !frail_ok && !smash_ok {
                    // All weights are 0: `NextFloat(0)` is 0 and the first branch is returned (as in C#).
                    assert_eq!(mv, "VULNERABLE_SPORES_MOVE", "dead end after {seq:?}");
                    dead_ends += 1;
                } else {
                    match mv {
                        "VULNERABLE_SPORES_MOVE" => assert!(vulnerable_ok, "cooldown 3: {seq:?}"),
                        "FRAIL_SPORES_MOVE" => assert!(frail_ok, "cooldown 2: {seq:?}"),
                        _ => assert!(smash_ok, "CannotRepeat: {seq:?}"),
                    }
                }
                match mv {
                    "VULNERABLE_SPORES_MOVE" => assert!(s.g.has_power(P, PowerId::VulnerablePower)),
                    "FRAIL_SPORES_MOVE" => assert!(s.g.has_power(P, PowerId::FrailPower)),
                    _ => {}
                }
                seq.push(mv);
            }
            seen.extend(seq);
        }
        for m in ["VULNERABLE_SPORES_MOVE", "FRAIL_SPORES_MOVE", "SMASH_MOVE"] {
            assert!(seen.contains(&m), "{m} never chosen");
        }
        assert!(dead_ends > 0, "the all-weights-zero case is exercised");
    }
}

#[test]
fn fogmog_summons_an_eye_then_swipes_and_headbutts() {
    for (asc, swipe, headbutt, max_hp) in [(0, 8, 14, 74), (10, 9, 16, 78)] {
        let mut after_swipe: Vec<&'static str> = Vec::new();
        for i in 0..6 {
            let mut s = encounter(&format!("FG{i}"), EncounterId::FogmogNormal, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::Fogmog]);
            let fog = enemy(&s, 0);
            assert_eq!(slot(&s, fog), Some("fogmog"));
            assert_eq!(hp(&s, fog), max_hp);
            assert!(matches!(monster::intents(&s.g, fog)[..], [Intent::Summon]));
            assert_eq!(next_move(&s, fog), "ILLUSION_MOVE");
            end_turns(&mut s, 1);
            assert_eq!(monster_ids(&s), vec![MonsterId::EyeWithTeeth, MonsterId::Fogmog], "the illusion slot comes first");
            let eye = enemy(&s, 0);
            assert_eq!(slot(&s, eye), Some("illusion"));
            assert_eq!(hp(&s, eye), 6);
            assert_eq!(power(&s, eye, PowerId::IllusionPower), 1);
            assert_eq!(power(&s, eye, PowerId::MinionPower), 1);
            assert!(!monster_b(MonsterId::EyeWithTeeth).should_disappear_from_doom());
            assert!(matches!(monster::intents(&s.g, eye)[..], [Intent::Status(n)] if n.get(&s.g, eye) == 3));
            let mut prev = "ILLUSION_MOVE";
            let mut dazed = 0;
            for _ in 0..9 {
                let mv = next_move(&s, fog);
                let st = strength(&s, fog);
                let expected = match mv {
                    "SWIPE_MOVE" | "SWIPE_RANDOM_MOVE" => swipe + st,
                    "HEADBUTT_MOVE" => headbutt + st,
                    other => panic!("unexpected move {other}"),
                };
                match prev {
                    "ILLUSION_MOVE" | "HEADBUTT_MOVE" => assert_eq!(mv, "SWIPE_MOVE"),
                    "SWIPE_MOVE" => {
                        assert!(mv == "SWIPE_RANDOM_MOVE" || mv == "HEADBUTT_MOVE");
                        after_swipe.push(mv);
                    }
                    "SWIPE_RANDOM_MOVE" => assert_eq!(mv, "HEADBUTT_MOVE"),
                    _ => unreachable!(),
                }
                assert_eq!(next_move(&s, eye), "DISTRACT_MOVE");
                let before = player_hp(&s);
                s.step(Action::EndTurn);
                assert_eq!(before - player_hp(&s), expected, "{mv}");
                dazed += 3;
                assert_eq!(count_all(&s, CardId::Dazed), dazed, "three Dazed per Distract");
                if mv != "HEADBUTT_MOVE" {
                    assert_eq!(strength(&s, fog), st + 1);
                }
                prev = mv;
            }
        }
        assert!(after_swipe.contains(&"SWIPE_RANDOM_MOVE") && after_swipe.contains(&"HEADBUTT_MOVE"), "{after_swipe:?}");
    }
}

#[test]
fn eye_with_teeth_revives_until_fogmog_dies() {
    let mut s = encounter("OG", EncounterId::FogmogNormal, 0);
    end_turns(&mut s, 1);
    let (eye, fog) = (enemy(&s, 0), enemy(&s, 1));
    hit(&mut s, eye, 6);
    assert!(s.g.is_dead(eye));
    assert!(s.in_combat());
    assert!(s.g.combat().enemies.contains(&eye));
    assert!(!s.g.is_hittable(eye));
    let dazed = count_all(&s, CardId::Dazed);
    end_turns(&mut s, 1);
    assert_eq!(hp(&s, eye), 6, "revived by its next move");
    assert_eq!(count_all(&s, CardId::Dazed), dazed, "no Distract on the revive turn");
    assert_eq!(next_move(&s, eye), "DISTRACT_MOVE");
    end_turns(&mut s, 1);
    assert_eq!(count_all(&s, CardId::Dazed), dazed + 3);
    hit(&mut s, fog, 999);
    assert_eq!(s.context(), Context::CombatOver { victory: true });
}

#[test]
fn inklets_jab_and_branch() {
    for (asc, jab, whirl, gaze, hp_range) in [(0, 3, 2, 10, 11..=17), (10, 4, 3, 11, 12..=18)] {
        let mut after_jab: Vec<&'static str> = Vec::new();
        for i in 0..6 {
            let mut s = encounter(&format!("IK{i}"), EncounterId::InkletsNormal, asc);
            assert_eq!(monster_ids(&s), vec![MonsterId::Inklet; 3]);
            let es: Vec<CreatureId> = s.g.combat().enemies.clone();
            for (k, e) in es.iter().enumerate() {
                assert!(hp_range.contains(&hp(&s, *e)));
                assert_eq!(power(&s, *e, PowerId::SlipperyPower), 1);
                assert_eq!(s.g.monster(*e).state[0], (k == 1) as i32, "MiddleInklet");
            }
            assert_eq!(moves(&s), vec!["JAB_MOVE", "WHIRLWIND_MOVE", "JAB_MOVE"]);
            let mut prev: Vec<&'static str> = Vec::new();
            for turn in 0..8 {
                let now = moves(&s);
                let mut expected = 0;
                for (k, mv) in now.iter().enumerate() {
                    expected += match *mv {
                        "JAB_MOVE" => jab,
                        "WHIRLWIND_MOVE" => 3 * whirl,
                        "PIERCING_GAZE_MOVE" => gaze,
                        other => panic!("unexpected move {other}"),
                    };
                    if turn > 0 {
                        if prev[k] == "JAB_MOVE" {
                            assert!(*mv == "PIERCING_GAZE_MOVE" || *mv == "WHIRLWIND_MOVE");
                            after_jab.push(*mv);
                        } else {
                            assert_eq!(*mv, "JAB_MOVE", "Whirlwind and Piercing Gaze lead back to Jab");
                        }
                    }
                }
                let before = player_hp(&s);
                s.step(Action::EndTurn);
                assert_eq!(before - player_hp(&s), expected, "turn {turn}: {now:?}");
                prev = now;
            }
        }
        assert!(after_jab.contains(&"PIERCING_GAZE_MOVE") && after_jab.contains(&"WHIRLWIND_MOVE"));
    }
}

#[test]
fn slithering_strangler_constricts_between_attacks() {
    for (asc, thwack, lash, hp_range) in [(0, 7, 12, 53..=55), (10, 8, 13, 54..=56)] {
        let mut seen: Vec<&'static str> = Vec::new();
        for i in 0..6 {
            let mut s = solo_seed(&format!("SS{i}"), MonsterId::SlitheringStrangler, asc);
            let en = enemy(&s, 0);
            assert!(hp_range.contains(&hp(&s, en)));
            for turn in 0..8 {
                let mv = next_move(&s, en);
                // Constrict hurts at the end of the player's own turn, before the enemy acts.
                let constrict = power(&s, P, PowerId::ConstrictPower);
                assert_eq!(constrict, 3 * ((turn + 1) / 2) as i32);
                let expected = constrict
                    + match mv {
                        "CONSTRICT" => 0,
                        "THWACK" => thwack,
                        "LASH" => lash,
                        other => panic!("unexpected move {other}"),
                    };
                assert_eq!(mv == "CONSTRICT", turn % 2 == 0, "Constrict every other turn");
                let before = player_hp(&s);
                s.step(Action::EndTurn);
                assert_eq!(before - player_hp(&s), expected, "{mv} on turn {turn}");
                if mv == "THWACK" {
                    assert_eq!(block(&s, en), 5);
                }
                seen.push(mv);
            }
            // Constrict ends when the strangler dies.
            hit(&mut s, en, 999);
            assert!(!s.g.has_power(P, PowerId::ConstrictPower));
        }
        assert!(seen.contains(&"THWACK") && seen.contains(&"LASH"));
    }
}

#[test]
fn constrict_damage_is_blockable_and_unpowered() {
    let mut s = solo(MonsterId::BigDummy, 0);
    let en = enemy(&s, 0);
    s.with_cx(|cx| PowerCmd::apply(cx, PowerId::ConstrictPower, P, Dec::from_i32(3), Some(en), None).map(|_| ()));
    apply_power(&mut s, P, PowerId::VulnerablePower, 2);
    let before = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), before - 3, "Vulnerable does not apply");
    play(&mut s, DEF, None);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), before - 3, "5 block absorbs it");
    assert_eq!(power(&s, P, PowerId::ConstrictPower), 3);
}

// ------------------------------------------------------------------ remaining encounters

#[test]
fn flyconid_normal_adds_a_random_medium_slime() {
    let mut seen = Vec::new();
    for i in 0..10 {
        let s = encounter(&format!("FN{i}"), EncounterId::FlyconidNormal, 0);
        let ids = monster_ids(&s);
        let slime = encounter_rng(&s, EncounterId::FlyconidNormal).next_item(&[MonsterId::LeafSlimeM, MonsterId::TwigSlimeM]).unwrap();
        assert_eq!(ids, vec![slime, MonsterId::Flyconid]);
        seen.push(slime);
    }
    assert!(seen.contains(&MonsterId::LeafSlimeM) && seen.contains(&MonsterId::TwigSlimeM));
}

#[test]
fn snapping_jaxfruit_normal_pairs_it_with_a_flyconid() {
    let s = encounter("OG", EncounterId::SnappingJaxfruitNormal, 0);
    assert_eq!(monster_ids(&s), vec![MonsterId::SnappingJaxfruit, MonsterId::Flyconid]);
    assert_eq!(next_move(&s, enemy(&s, 0)), "ENERGY_ORB_MOVE");
}

#[test]
fn slimes_normal_orders_the_small_slimes_by_a_coin_flip() {
    let mut seen = Vec::new();
    for i in 0..10 {
        let s = encounter(&format!("SN{i}"), EncounterId::SlimesNormal, 0);
        let flag = encounter_rng(&s, EncounterId::SlimesNormal).next_bool();
        let (a, b) = if flag { (MonsterId::LeafSlimeS, MonsterId::TwigSlimeS) } else { (MonsterId::TwigSlimeS, MonsterId::LeafSlimeS) };
        assert_eq!(monster_ids(&s), vec![MonsterId::TwigSlimeM, MonsterId::LeafSlimeM, a, b]);
        seen.push(flag);
    }
    assert!(seen.contains(&true) && seen.contains(&false));
}

#[test]
fn slimes_weak_draws_small_medium_small() {
    let small = [MonsterId::LeafSlimeS, MonsterId::TwigSlimeS];
    let medium = [MonsterId::LeafSlimeM, MonsterId::TwigSlimeM];
    for i in 0..10 {
        let s = encounter(&format!("SW{i}"), EncounterId::SlimesWeak, 0);
        let mut rng = encounter_rng(&s, EncounterId::SlimesWeak);
        let first = rng.next_item(&small).unwrap();
        let rest: Vec<MonsterId> = small.iter().copied().filter(|m| *m != first).collect();
        let last = rng.next_item(&rest).unwrap();
        let mid = rng.next_item(&medium).unwrap();
        assert_eq!(monster_ids(&s), vec![first, mid, last]);
        assert!(EncounterId::SlimesWeak.def().is_weak);
    }
}

#[test]
fn slithering_strangler_normal_picks_its_companions() {
    let small = [MonsterId::LeafSlimeS, MonsterId::TwigSlimeS];
    let medium = [MonsterId::LeafSlimeM, MonsterId::TwigSlimeM];
    let mut sizes = Vec::new();
    for i in 0..16 {
        let s = encounter(&format!("SL{i}"), EncounterId::SlitheringStranglerNormal, 0);
        let mut rng = encounter_rng(&s, EncounterId::SlitheringStranglerNormal);
        let mut expected = match rng.next_item(&[0, 1, 2]).unwrap() {
            0 => vec![MonsterId::SnappingJaxfruit],
            1 => vec![rng.next_item(&medium).unwrap()],
            _ => {
                let a = rng.next_item(&small).unwrap();
                let b = rng.next_item(&small).unwrap();
                vec![a, b]
            }
        };
        expected.push(MonsterId::SlitheringStrangler);
        assert_eq!(monster_ids(&s), expected);
        sizes.push(expected.len());
    }
    assert!(sizes.contains(&2) && sizes.contains(&3));
}

#[test]
fn every_overgrowth_encounter_plays_out() {
    let all = [
        EncounterId::BygoneEffigyElite,
        EncounterId::ByrdonisElite,
        EncounterId::CeremonialBeastBoss,
        EncounterId::CubexConstructNormal,
        EncounterId::FlyconidNormal,
        EncounterId::FogmogNormal,
        EncounterId::FuzzyWurmCrawlerWeak,
        EncounterId::InkletsNormal,
        EncounterId::MawlerNormal,
        EncounterId::OvergrowthCrawlers,
        EncounterId::PhrogParasiteElite,
        EncounterId::RubyRaidersNormal,
        EncounterId::ShrinkerBeetleWeak,
        EncounterId::SlimesNormal,
        EncounterId::SlimesWeak,
        EncounterId::SlitheringStranglerNormal,
        EncounterId::SnappingJaxfruitNormal,
        EncounterId::TheKinBoss,
        EncounterId::VantomBoss,
        EncounterId::VineShamblerNormal,
    ];
    for e in all {
        for (i, asc) in [(0u32, 0u8), (1, 10)] {
            let run = |seed: &str| {
                let mut s = tank_with(seed, asc, &[(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (CardId::Bash, 0), (DEF, 0), (DEF, 0)]);
                s.start_combat(SandboxCombat::Encounter(e));
                assert!(sts2::core::registry::encounter_b(e).ported(), "{e:?}");
                for c in s.g.combat().enemies.clone() {
                    assert!(monster_b(s.g.monster(c).id).ported(), "{:?}", s.g.monster(c).id);
                }
                let steps = random_playout(&mut s, 77 + i, 20_000);
                assert_eq!(s.context(), Context::CombatOver { victory: true }, "{e:?} at ascension {asc}");
                (steps, s.state_hash())
            };
            let seed = format!("PLAY{i}");
            assert_eq!(run(&seed), run(&seed), "{e:?} is deterministic");
        }
    }
}
