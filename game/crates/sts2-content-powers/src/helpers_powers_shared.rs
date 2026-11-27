//! Helpers shared by the `powers-shared` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    // `IllusionPower.ReviveMove` (see `illusion_power.rs`).
    r.stun_move(crate::illusion_power::REVIVE_MOVE, crate::illusion_power::revive_move);
}

/// `card.Affliction is T`
pub fn has_affliction(g: &Game, card: CardUid, id: AfflictionId) -> bool {
    g.card(card).afflict.as_ref().is_some_and(|a| a.id == id)
}

/// Clears affliction `id` from every card in player `p`'s combat piles (`p.PlayerCombatState.AllCards`).
pub fn clear_afflictions(g: &mut Game, p: PlayerId, id: AfflictionId) {
    for c in g.combat_cards_of(p) {
        if has_affliction(g, c, id) {
            CardCmd::clear_affliction(g, c);
        }
    }
}
