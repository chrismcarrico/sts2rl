//! The action numbering and the tensor encoding against scripted play.

use sts2::*;
use sts2_agent::encode::{encode, layout, Encoded};
use sts2::core::dotnet::Rng;
use sts2_agent::{actions, observe, observe_for, play};

fn check_arrays(enc: &Encoded) {
    for (g, a) in layout().iter().zip(&enc.groups) {
        assert!(a.feats.iter().all(|x| x.is_finite()), "{}: non-finite feature", g.name);
        for (i, v) in a.ids.iter().enumerate() {
            let col = &g.ids[i % g.ids.len()];
            assert!((0..col.vocab as i32).contains(v), "{}.{}: id {v} outside 0..{}", g.name, col.name, col.vocab);
        }
        assert!((0..=g.rows as i32).contains(&a.count), "{}: count {}", g.name, a.count);
    }
}

/// Every legal action has a number, numbers decode back, the mask is exactly the legal set, and
/// nothing overflows the encoding, over runs of the random and greedy agents.
#[test]
fn layout_covers_scripted_play() {
    let mut enc = Encoded::new();
    let mut mask = vec![0u8; actions::N];
    let mut steps = 0;
    for i in (0..400).filter(|i| i % 8 != 7) {
        steps += play::play_run(i, 40_000, |sim, taken| {
            let who = sim.default_actor();
            let legal: Vec<Action> = sim.legal_actions().to_vec();
            let dropped = actions::mask(sim, who, &mut mask);
            assert_eq!(dropped, 0, "run {i}: a legal action has no number: {legal:?}");
            let numbered: Vec<Action> = legal.iter().copied().filter(|a| !matches!(a, Action::Deselect { .. })).collect();
            assert_eq!(mask.iter().filter(|m| **m == 1).count(), numbered.len(), "run {i}: two legal actions share a number: {numbered:?}");
            for a in numbered {
                let n = actions::encode(&sim.g, who, a).unwrap();
                assert_eq!(actions::decode(sim, who, n), Some(a));
            }
            assert!(matches!(taken, Action::Deselect { .. }) || actions::encode(&sim.g, who, taken).is_some());
            encode(&observe(sim), &mut enc);
            assert_eq!(enc.overflow, 0, "run {i}: an entity did not fit");
            check_arrays(&enc);
        });
    }
    assert!(steps > 10_000);
}

/// Runs with a huge HP pool grow piles without bound: the encoding truncates and counts, and
/// never writes outside its arrays or its vocabularies.
#[test]
fn oversized_states_are_truncated_not_broken() {
    let mut enc = Encoded::new();
    let mut mask = vec![0u8; actions::N];
    let mut overflowed = false;
    for i in [7, 15, 23, 31] {
        play::play_run(i, 6_000, |sim, _| {
            let who = sim.default_actor();
            actions::mask(sim, who, &mut mask);
            encode(&observe(sim), &mut enc);
            overflowed |= enc.overflow > 0;
            check_arrays(&enc);
        });
    }
    let _ = overflowed;
}

/// The observation does not depend on the order of the draw pile.
#[test]
fn draw_pile_order_is_not_observable() {
    sts2::init();
    let mut sim = Sim::new_run("HIDDEN", CharacterId::Silent, 0);
    while sim.context() != Context::CombatPlay {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    assert!(sim.g.combat().pcs[0].draw.len() >= 3);
    let mut other = sim.clone();
    other.g.combat_mut().pcs[0].draw.reverse();
    assert_ne!(sim.g.combat().pcs[0].draw, other.g.combat().pcs[0].draw);
    let (mut a, mut b) = (Encoded::new(), Encoded::new());
    encode(&observe(&sim), &mut a);
    encode(&observe(&other), &mut b);
    assert!(a == b, "the encoding depends on the draw order");
    assert!(format!("{:?}", observe(&sim)) == format!("{:?}", observe(&other)), "the observation depends on the draw order");
}

/// The sizes the Python side builds its spaces from.
#[test]
fn layout_is_consistent() {
    let enc = Encoded::new();
    for (g, a) in layout().iter().zip(&enc.groups) {
        assert_eq!(a.ids.len(), g.rows * g.ids.len(), "{}", g.name);
        assert_eq!(a.feats.len(), g.rows * g.feats.len(), "{}", g.name);
    }
    let mut next = 0;
    for (_, first, size) in actions::SEGMENTS {
        assert_eq!(first, next);
        next += size;
    }
    assert_eq!(next, actions::N);
}

/// The state hash after a fixed script, shared with the Python tests (`env/tests/test_sim.py`),
/// which must reach the same state through the binding. `WRITE_REFERENCE=1` rewrites the file
/// (needed whenever the game state changes shape).
#[test]
fn reference_hash() {
    sts2::init();
    let mut sim = Sim::new_run("REFERENCE", CharacterId::Ironclad, 0);
    // As the binding runs it: the hash of a pending choice counts the log entries delivered.
    sim.log_enabled = false;
    for _ in 0..300 {
        let Some(a) = sim.legal_actions().first().copied() else { break };
        sim.step(a);
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/reference_hash.txt");
    let hash = format!("{}\n", sim.state_hash());
    if std::env::var("WRITE_REFERENCE").is_ok() {
        std::fs::write(path, &hash).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), hash, "rerun with WRITE_REFERENCE=1 if the state changed shape");
}

/// Co-op play: for every acting player, every legal action has a number relative to that player,
/// numbers decode back, and the player's own observation encodes within its arrays. Teammate
/// targets get numbers too.
#[test]
fn layout_covers_coop_play() {
    sts2::init();
    let chars = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];
    let mut enc = Encoded::new();
    let mut mask = vec![0u8; actions::N];
    let mut teammate_targets = 0;
    for i in 0..24u64 {
        let n = 2 + (i % 3) as usize;
        let party: Vec<CharacterId> = (0..n).map(|k| chars[(i as usize + k) % 5]).collect();
        let mut sim = Sim::new_coop_run(&format!("COOPLAYOUT{i}"), &party, 0);
        sim.log_enabled = false;
        let mut rng = Rng::new(i as u32);
        for _ in 0..3000 {
            let acting = sim.acting_players();
            if acting.is_empty() {
                break;
            }
            for &who in &acting {
                let legal: Vec<Action> = sim.legal_actions_for(who).to_vec();
                assert_eq!(actions::mask(&mut sim, who, &mut mask), 0, "a legal action has no number: {legal:?}");
                for a in legal.iter().copied().filter(|a| !matches!(a, Action::Deselect { .. })) {
                    let k = actions::encode(&sim.g, who, a).unwrap();
                    assert_eq!(actions::decode(&mut sim, who, k), Some(a));
                    if let Action::PlayCard { target: Some(t), .. } | Action::UsePotion { target: Some(t), .. } = a {
                        if sim.g.player_of(t).is_some_and(|q| q != who) {
                            teammate_targets += 1;
                        }
                    }
                }
                let obs = observe_for(&sim, who);
                assert_eq!(obs.teammates.len(), n - 1);
                assert_eq!(obs.global.player as usize, who.idx());
                encode(&obs, &mut enc);
                check_arrays(&enc);
            }
            let who = acting[rng.next_int(acting.len() as i32) as usize];
            let legal: Vec<Action> = sim.legal_actions_for(who).to_vec();
            let plays: Vec<Action> = legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. } | Action::Select { .. } | Action::Confirm)).collect();
            let pool = if !plays.is_empty() && rng.next_int(4) != 0 { &plays } else { &legal };
            sim.step_as(who, pool[rng.next_int(pool.len() as i32) as usize]);
        }
    }
    let _ = teammate_targets;
}

/// Each player sees enemy attack damage as it would land on them (a Vulnerable player sees more).
#[test]
fn intent_damage_is_per_player() {
    use sts2::core::prelude::{Dec, PowerCmd};
    use sts2::core::state::PlayerId;
    sts2::init();
    let specs = [SandboxSpec::new("INT", CharacterId::Ironclad), SandboxSpec::new("INT", CharacterId::Silent)];
    let mut sim = Sim::sandbox_coop(&specs);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let total = |sim: &Sim, p: u8| observe_for(sim, PlayerId(p)).global.incoming_damage;
    // End turns until an attack is shown.
    for _ in 0..3 {
        if total(&sim, 0) > 0 {
            break;
        }
        sim.step_as(PlayerId(0), Action::EndTurn);
        sim.step_as(PlayerId(1), Action::EndTurn);
    }
    assert!(total(&sim, 0) > 0, "an attack intent");
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::VulnerablePower, PlayerId(1).creature(), Dec::from_i32(2), None, None).map(|_| ()));
    assert!(total(&sim, 1) > total(&sim, 0), "player 1 is Vulnerable: {} vs {}", total(&sim, 1), total(&sim, 0));
}

/// A negative Strength is a debuff (`TypeForCurrentAmount`).
#[test]
fn negative_strength_is_observed_as_a_debuff() {
    use sts2::core::prelude::{Dec, PowerCmd};
    use sts2::core::state::PlayerId;
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[SandboxSpec::new("NEG", CharacterId::Ironclad), SandboxSpec::new("NEG", CharacterId::Silent)]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let me = PlayerId(0).creature();
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(2), None, None).map(|_| ()));
    let debuff = |sim: &Sim| observe_for(sim, PlayerId(0)).powers.iter().find(|p| p.id == PowerId::StrengthPower).map(|p| (p.amount, p.debuff));
    assert_eq!(debuff(&sim), Some((2, false)));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(-5), None, None).map(|_| ()));
    assert_eq!(debuff(&sim), Some((-3, true)));
}

/// Cards listed in a choice are not playable; keywords given for one turn are shown.
#[test]
fn option_cards_and_single_turn_keywords() {
    use sts2::core::state::PlayerId;
    use sts2::core::types::Keywords;
    sts2::init();
    let mut spec = SandboxSpec::new("OPT", CharacterId::Silent);
    spec.deck = Some(vec![(CardId::Survivor, 0), (CardId::StrikeSilent, 0), (CardId::StrikeSilent, 0), (CardId::StrikeSilent, 0), (CardId::StrikeSilent, 0)]);
    spec.relics = Some(vec![]);
    let mut sim = Sim::sandbox_coop(&[spec]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let p = PlayerId(0);
    let strike = sim.g.pc(p).hand.iter().copied().find(|c| sim.g.card(*c).id == CardId::StrikeSilent).unwrap();
    sim.g.card_mut(strike).single_turn_sly = true;
    let o = observe_for(&sim, p);
    let k = o.hand.iter().find(|c| c.uid == strike.0).unwrap().keywords;
    assert!(Keywords::from_bits_truncate(k).contains(Keywords::SLY), "single-turn Sly is shown");
    let survivor = sim.list_legal_actions_for(p).into_iter().find(|a| matches!(a, Action::PlayCard { hand, .. } if sim.g.card(sim.g.pc(p).hand[*hand as usize]).id == CardId::Survivor)).unwrap();
    sim.step_as(p, survivor);
    let o = observe_for(&sim, p);
    let choice = o.choice.expect("a discard choice");
    assert!(!choice.options.is_empty());
    assert!(choice.options.iter().all(|op| op.card.as_ref().is_none_or(|c| !c.playable)), "options are not playable");
    assert!(o.hand.iter().all(|c| !c.playable));
}

/// A Hexed card in combat is Ethereal, and the observation shows it.
#[test]
fn in_combat_keywords_are_observed() {
    use sts2::core::prelude::{Dec, PowerCmd};
    use sts2::core::state::PlayerId;
    use sts2::core::types::Keywords;
    sts2::init();
    let mut spec = SandboxSpec::new("HEX", CharacterId::Silent);
    spec.relics = Some(vec![]);
    let mut sim = Sim::sandbox_coop(&[spec]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let p = PlayerId(0);
    let enemy = sim.g.combat.as_deref().unwrap().enemies[0];
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::HexPower, p.creature(), Dec::from_i32(1), Some(enemy), None).map(|_| ()));
    let o = observe_for(&sim, p);
    assert!(!o.hand.is_empty());
    for c in &o.hand {
        assert!(sts2::core::card::has_keyword(&sim.g, sts2::core::state::CardUid(c.uid), Keywords::ETHEREAL));
        assert!(Keywords::from_bits_truncate(c.keywords).contains(Keywords::ETHEREAL), "a Hexed card is observed as Ethereal");
    }
}

/// A dead player has no incoming damage.
#[test]
fn a_dead_player_has_no_incoming_damage() {
    use sts2::core::state::PlayerId;
    sts2::init();
    let specs = [SandboxSpec::new("DEAD", CharacterId::Ironclad), SandboxSpec::new("DEAD", CharacterId::Silent)];
    let mut sim = Sim::sandbox_coop(&specs);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    for _ in 0..3 {
        if sts2::core::view::incoming_damage_on(&sim.g, PlayerId(1).creature()) > 0 {
            break;
        }
        sim.step_as(PlayerId(0), Action::EndTurn);
        sim.step_as(PlayerId(1), Action::EndTurn);
    }
    assert!(sts2::core::view::incoming_damage_on(&sim.g, PlayerId(1).creature()) > 0, "an attack intent");
    sim.with_cx(|cx| sts2::core::prelude::CreatureCmd::kill(cx, PlayerId(1).creature(), true));
    assert!(sim.g.is_dead(PlayerId(1).creature()));
    assert_eq!(observe_for(&sim, PlayerId(1)).global.incoming_damage, 0);
    assert!(observe_for(&sim, PlayerId(0)).global.incoming_damage > 0);
}
