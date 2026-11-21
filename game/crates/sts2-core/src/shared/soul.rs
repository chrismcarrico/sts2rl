//! `Soul`'s static factories.

use crate::combat;
use crate::gen::CardId;
use crate::state::*;

/// `Soul.Create(owner, amount, combatState)`: `amount` fresh `Soul` combat cards (no pile yet).
pub fn create(g: &mut Game, p: PlayerId, amount: i32) -> Vec<CardUid> {
    (0..amount).map(|_| combat::create_card(g, p, CardId::Soul)).collect()
}
