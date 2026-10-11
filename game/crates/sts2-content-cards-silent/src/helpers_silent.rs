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

/// `Shiv.CreateInHand(owner, combatState)`
pub fn create_shiv_in_hand(cx: &mut Cx) -> R<Option<CardUid>> {
    Ok(create_shivs_in_hand(cx, 1)?.into_iter().next())
}
