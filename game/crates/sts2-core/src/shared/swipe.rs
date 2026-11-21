//! `SwipePower` members called from the thieving monsters.

use crate::cmd::card_pile;
use crate::exec::{Cx, R};
use crate::state::*;

/// `SwipePower.Steal(card)`: `StolenCard` is the power's `card`, `Target` its `target`.
/// The deck copy leaves the deck but stays allocated so `BeforeDeath` can hand it back.
pub fn steal(cx: &mut Cx, power: PowerRef, card: CardUid) -> R {
    let victim = cx.card(card).owner.creature();
    cx.power_mut(power).target = Some(victim);
    cx.power_mut(power).card = Some(card);
    if let Some(deck_version) = cx.card(card).deck_version {
        card_pile::remove_from_deck_keeping(cx, deck_version)?;
    }
    Ok(())
}
