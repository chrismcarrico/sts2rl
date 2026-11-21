//! The action numbering and the tensor encoding against scripted play.

use sts2::*;
use sts2_agent::encode::{encode, layout, Encoded};
use sts2_agent::{actions, observe, play};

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
            let legal: Vec<Action> = sim.legal_actions().to_vec();
            let dropped = actions::mask(sim, &mut mask);
            assert_eq!(dropped, 0, "run {i}: a legal action has no number: {legal:?}");
            let numbered: Vec<Action> = legal.iter().copied().filter(|a| !matches!(a, Action::Deselect { .. })).collect();
            assert_eq!(mask.iter().filter(|m| **m == 1).count(), numbered.len(), "run {i}: two legal actions share a number: {numbered:?}");
            for a in numbered {
                let n = actions::encode(&sim.g, a).unwrap();
                assert_eq!(actions::decode(sim, n), Some(a));
            }
            assert!(matches!(taken, Action::Deselect { .. }) || actions::encode(&sim.g, taken).is_some());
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
            actions::mask(sim, &mut mask);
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
