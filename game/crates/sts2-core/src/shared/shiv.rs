//! `Shiv`'s static factories, used by cards, powers, relics and potions.

use crate::cmd::card_pile;
use crate::combat;
use crate::dispatch as hook;
use crate::exec::{Cx, R};
use crate::gen::CardId;
use crate::state::*;
use crate::types::*;

/// `Shiv.CreateInHand(owner, count, combatState)`
pub fn create_in_hand(cx: &mut Cx, p: PlayerId, count: i32) -> R<Vec<CardUid>> {
    if count == 0 {
        return Ok(Vec::new());
    }
    if hook::is_over_or_ending(cx.g) {
        return Ok(Vec::new());
    }
    let mut shivs = Vec::new();
    for _ in 0..count {
        shivs.push(combat::create_card(cx.g, p, CardId::Shiv));
    }
    card_pile::add_generated_cards_to_combat(cx, &shivs, PileType::Hand, true, CardPilePosition::Bottom)?;
    Ok(shivs)
}

/// `Shiv.CreateInHand(owner, combatState)`
pub fn create_one_in_hand(cx: &mut Cx, p: PlayerId) -> R<Option<CardUid>> {
    Ok(create_in_hand(cx, p, 1)?.into_iter().next())
}

/// `card.Tags.Contains(CardTag.Shiv)`
pub fn is_shiv(g: &Game, card: CardUid) -> bool {
    g.card(card).tags().contains(Tags::SHIV)
}
