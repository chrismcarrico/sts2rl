//! Helpers shared by the `silent` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `dealer == Owner || Owner.Pets.Contains(dealer)` (`Creature.Pets` is empty for a monster).
pub fn is_owner_or_pet(g: &Game, owner: CreatureId, dealer: Option<CreatureId>) -> bool {
    if dealer == Some(owner) {
        return true;
    }
    match dealer {
        Some(d) => g.creature(owner).is_player && g.combat().pets.contains(&d),
        None => false,
    }
}

/// `card.Tags.Contains(CardTag.Shiv)`
pub fn is_shiv(g: &Game, card: CardUid) -> bool {
    g.card(card).tags().contains(Tags::SHIV)
}
