//! Helpers shared by the `relics-event-a` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `(EnchantmentModel)original.Enchantment.MutableClone()` followed by
/// `CardCmd.Enchant(clone, card, clone.Amount)`: the clone keeps the original's fields.
pub fn enchant_with_clone_of(g: &mut Game, original: CardUid, card: CardUid) {
    let Some(e) = g.card(original).enchant.clone() else { return };
    CardCmd::enchant(g, e.id, card, Dec::from_i32(e.amount));
    if let Some(n) = g.card_mut(card).enchant.as_mut() {
        n.state = e.state;
        n.disabled = e.disabled;
    }
}

/// `CardFactory.CreateForReward(player, cardCount, options)`, which applies the player-count filter
/// (`FilterForPlayerCount`): multiplayer-only cards are kept with several players.
pub fn create_for_reward_for_player_count(cx: &mut Cx, who: PlayerId, count: usize, options: &CardCreationOptions) -> R<Vec<CardUid>> {
    rewards::create_for_reward(cx, who, count, options)
}
