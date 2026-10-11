//! Helpers shared by the `relics-event-a` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `ArchaicTooth.TranscendenceUpgrades` (starter card -> ancient card), in dictionary order.
pub const TRANSCENDENCE_UPGRADES: [(CardId, CardId); 5] = [
    (CardId::Bash, CardId::Break),
    (CardId::Neutralize, CardId::Suppress),
    (CardId::Unleash, CardId::Protector),
    (CardId::FallingStar, CardId::MeteorShower),
    (CardId::Dualcast, CardId::Quadcast),
];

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

/// `CardCmd.TransformTo<T>(original)`: the replacement is created in the original's `CardScope`.
pub fn transform_to(cx: &mut Cx, original: CardUid, id: CardId) -> R {
    let replacement = if cx.card(original).pile.is_combat_pile() && cx.in_combat() { combat::create_card(cx.g, id) } else { run::create_card(cx.g, id) };
    CardCmd::transform(cx, original, replacement)?;
    Ok(())
}
