//! Helpers shared by the `misc` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `EnchantmentModel.DynamicVars[key].BaseValue` for a var that is never written per instance
/// (the canonical value from the generated table).
pub fn enchantment_var(id: EnchantmentId, key: Var) -> Dec {
    id.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("enchantment {id:?} has no var {key:?}")).base
}

/// The enchantment instance on `card` (`this` inside an `EnchantmentModel`).
pub fn enchantment(g: &Game, card: CardUid) -> &EnchantInst {
    g.card(card).enchant.as_ref().expect("enchantment")
}

/// Mutable form of [`enchantment`].
pub fn enchantment_mut(g: &mut Game, card: CardUid) -> &mut EnchantInst {
    g.card_mut(card).enchant.as_mut().expect("enchantment")
}

/// A potion's `DynamicVars[key]` as `(BaseValue, Props)` (`DamageVar` / `BlockVar`).
pub fn potion_var_with_props(id: PotionId, key: Var) -> (Dec, ValueProp) {
    let v = id.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("potion {id:?} has no var {key:?}"));
    (v.base, v.props)
}

/// `CreatureCmd.GainBlock(creature, DynamicVars.Block, null)` for a potion's `BlockVar`.
pub fn gain_block_potion_var(cx: &mut Cx, creature: CreatureId, id: PotionId, key: Var) -> R<Dec> {
    let (amount, props) = potion_var_with_props(id, key);
    CreatureCmd::gain_block(cx, creature, amount, props, None)
}
