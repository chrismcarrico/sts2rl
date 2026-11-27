//! Helpers shared by the `events-ancient` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// An ancient's `RelicOption<T>()` list for `event` (page `INITIAL`).
pub fn relic_options(event: EventId, relics: &[RelicId]) -> Vec<EventOption> {
    relics.iter().map(|r| event::relic_option(event, *r, "INITIAL")).collect()
}

/// `Owner.Deck.Cards.Count(ModelDb.Enchantment<T>().CanEnchant)`
pub fn count_enchantable(g: &Game, p: PlayerId, id: EnchantmentId) -> usize {
    g.player(p).deck.iter().filter(|c| CardCmd::can_enchant(g, id, **c)).count()
}
