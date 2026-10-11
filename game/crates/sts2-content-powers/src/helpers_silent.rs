//! Helpers shared by the `silent` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `Shiv.CreateInHand(owner, count, combatState)`: a static factory on the `Shiv` card class,
/// composed only of engine commands. Kept here (and in the other crates' `helpers_silent.rs`)
/// until `sts2_core::shared` has it; see `port/core_requests/silent.md` (`shiv-create-in-hand`).
pub fn create_shivs_in_hand(cx: &mut Cx, count: i32) -> R<Vec<CardUid>> {
    if count == 0 {
        return Ok(Vec::new());
    }
    if hook::is_over_or_ending(cx.g) {
        return Ok(Vec::new());
    }
    let mut shivs = Vec::new();
    for _ in 0..count {
        shivs.push(combat::create_card(cx.g, CardId::Shiv));
    }
    CardPileCmd::add_generated_cards_to_combat(cx, &shivs, PileType::Hand, true, CardPilePosition::Bottom)?;
    Ok(shivs)
}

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
