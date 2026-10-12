//! A fixed numbering of every action an agent can take, for a single `Discrete` action space.
//!
//! | segment | size | index within the segment |
//! |---|---|---|
//! | `EndTurn` | 1 | |
//! | `PlayCard` | `MAX_HAND * (1 + MAX_TARGETS)` | `hand * (1 + MAX_TARGETS) + target` |
//! | `UsePotion` | `MAX_POTIONS * (1 + MAX_TARGETS)` | `slot * (1 + MAX_TARGETS) + target` |
//! | `DiscardPotion` | `MAX_POTIONS` | `slot` |
//! | `Select` | `MAX_OPTIONS` | option index |
//! | `Confirm`, `Skip` | 1 each | |
//! | `Travel` | `MAP_COLS` | column of the map point |
//!
//! `target` is 0 for "no target" (or the player, for a potion drunk by its owner) and `1 + i` for
//! the enemy at position `i` of the combat's enemy list (`Observation::enemies`).
//! `Action::Deselect` has no number: undoing a pick is not something a policy needs.

use sts2::*;

pub const MAX_HAND: usize = MAX_CARDS_IN_HAND;
/// Enemy positions that can be targeted (most seen in scripted play: 6).
pub const MAX_TARGETS: usize = 8;
/// Belt slots (most seen: 9).
pub const MAX_POTIONS: usize = 10;
/// Options of one choice. A selection from a pile or the deck lists every card in it, so this
/// also bounds the deck size whose every card can be picked.
pub const MAX_OPTIONS: usize = 128;
pub const MAP_COLS: usize = sts2::core::map::MAP_WIDTH;

const PER_SOURCE: usize = 1 + MAX_TARGETS;
pub const END_TURN: usize = 0;
pub const PLAY_CARD: usize = END_TURN + 1;
pub const USE_POTION: usize = PLAY_CARD + MAX_HAND * PER_SOURCE;
pub const DISCARD_POTION: usize = USE_POTION + MAX_POTIONS * PER_SOURCE;
pub const SELECT: usize = DISCARD_POTION + MAX_POTIONS;
pub const CONFIRM: usize = SELECT + MAX_OPTIONS;
pub const SKIP: usize = CONFIRM + 1;
pub const TRAVEL: usize = SKIP + 1;
/// Size of the action space.
pub const N: usize = TRAVEL + MAP_COLS;

/// `(name, first index, size)` of every segment, in order.
pub const SEGMENTS: [(&str, usize, usize); 8] = [
    ("end_turn", END_TURN, 1),
    ("play_card", PLAY_CARD, MAX_HAND * PER_SOURCE),
    ("use_potion", USE_POTION, MAX_POTIONS * PER_SOURCE),
    ("discard_potion", DISCARD_POTION, MAX_POTIONS),
    ("select", SELECT, MAX_OPTIONS),
    ("confirm", CONFIRM, 1),
    ("skip", SKIP, 1),
    ("travel", TRAVEL, MAP_COLS),
];

fn target_code(g: &Game, target: Option<CreatureId>) -> Option<usize> {
    match target {
        None | Some(CreatureId::PLAYER) => Some(0),
        Some(t) => {
            let i = g.combat.as_deref()?.enemies.iter().position(|e| *e == t)?;
            (i < MAX_TARGETS).then_some(1 + i)
        }
    }
}

/// The number of `a` in the current state, or `None` if it has none (`Deselect`, or an index
/// beyond the layout's caps).
pub fn encode(g: &Game, a: Action) -> Option<usize> {
    match a {
        Action::EndTurn => Some(END_TURN),
        Action::PlayCard { hand, target } => ((hand as usize) < MAX_HAND).then(|| target_code(g, target)).flatten().map(|t| PLAY_CARD + hand as usize * PER_SOURCE + t),
        Action::UsePotion { slot, target } => ((slot as usize) < MAX_POTIONS).then(|| target_code(g, target)).flatten().map(|t| USE_POTION + slot as usize * PER_SOURCE + t),
        Action::DiscardPotion { slot } => ((slot as usize) < MAX_POTIONS).then_some(DISCARD_POTION + slot as usize),
        Action::Select { idx } => ((idx as usize) < MAX_OPTIONS).then_some(SELECT + idx as usize),
        Action::Confirm => Some(CONFIRM),
        Action::Skip => Some(SKIP),
        Action::Travel { col, .. } => (col >= 0 && (col as usize) < MAP_COLS).then_some(TRAVEL + col as usize),
        Action::Deselect { .. } => None,
    }
}

/// Writes 1 for every legal action's number into `mask` (length [`N`]), 0 elsewhere. Returns how
/// many legal actions other than `Deselect` have no number (0 unless a cap is exceeded).
pub fn mask(sim: &mut Sim, mask: &mut [u8]) -> usize {
    assert_eq!(mask.len(), N);
    mask.fill(0);
    let legal: Vec<Action> = sim.legal_actions().to_vec();
    let mut dropped = 0;
    for a in legal {
        match encode(&sim.g, a) {
            Some(i) => mask[i] = 1,
            None if matches!(a, Action::Deselect { .. }) => {}
            None => dropped += 1,
        }
    }
    dropped
}

/// The legal action with number `index`, if there is one.
pub fn decode(sim: &mut Sim, index: usize) -> Option<Action> {
    let legal: Vec<Action> = sim.legal_actions().to_vec();
    legal.into_iter().find(|a| encode(&sim.g, *a) == Some(index))
}
