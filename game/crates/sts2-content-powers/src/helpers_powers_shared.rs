//! Helpers shared by the `powers-shared` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    // `IllusionPower.ReviveMove` (see `illusion_power.rs`).
    r.stun_move(crate::illusion_power::REVIVE_MOVE, crate::illusion_power::revive_move);
}

/// `PlayerCombatState.AllCards` as a snapshot (hand, draw, discard, exhaust, play).
pub fn all_cards(g: &Game) -> Vec<CardUid> {
    let Some(cb) = g.combat.as_deref() else { return Vec::new() };
    ALL_PILES.iter().flat_map(|p| cb.pile(*p).iter().copied()).collect()
}

/// `card.Affliction is T`
pub fn has_affliction(g: &Game, card: CardUid, id: AfflictionId) -> bool {
    g.card(card).afflict.as_ref().is_some_and(|a| a.id == id)
}

/// Clears affliction `id` from every card in the combat piles.
pub fn clear_afflictions(g: &mut Game, id: AfflictionId) {
    for c in all_cards(g) {
        if has_affliction(g, c, id) {
            CardCmd::clear_affliction(g, c);
        }
    }
}

/// `PowerModel.GetTypeForAmount(customAmount)` on a canonical power.
pub fn get_type_for_amount(id: PowerId, amount: Dec) -> PowerType {
    let def = id.def();
    if def.stack == PowerStackType::Counter && def.allow_negative && amount < Dec::ZERO {
        return PowerType::Debuff;
    }
    if !def.allow_negative && def.ty == PowerType::Debuff && amount < Dec::ZERO {
        return PowerType::Buff;
    }
    def.ty
}
