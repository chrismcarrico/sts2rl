//! Run layer (map, rooms, rewards, events). Filled in by the run-layer milestone; the
//! pieces the combat core depends on live here already.

use crate::exec::{Cx, R};
use crate::gen::*;
use crate::registry::card_b;
use crate::state::*;
use crate::types::*;

/// `RunState.CreateCard(canonical, owner)`: a new pile-less card owned by the player.
pub fn create_card(g: &mut Game, id: CardId) -> CardUid {
    let uid = g.alloc_card(CardInst::new(id));
    card_b(id).after_created(g, uid);
    uid
}

/// `Hook.ModifyCardBeingAddedToDeck` (egg relics upgrade cards entering the deck).
pub fn modify_card_being_added_to_deck(_cx: &mut Cx, _card: CardUid) -> R {
    Ok(())
}

/// Adds a card to the player's deck without hooks (run setup).
pub fn add_starting_card(g: &mut Game, id: CardId) -> CardUid {
    let uid = create_card(g, id);
    g.card_mut(uid).floor_added = 1;
    g.card_mut(uid).pile = PileType::Deck;
    g.player.deck.push(uid);
    uid
}

/// `RelicGrabBag.Remove` on the player's and the shared grab bag.
pub fn remove_relic_from_grab_bags(_g: &mut Game, _id: RelicId) {}
