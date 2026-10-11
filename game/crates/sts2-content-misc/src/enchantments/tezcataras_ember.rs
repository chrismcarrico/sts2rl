// PORT-STATUS: done
//! `TezcatarasEmber` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/TezcatarasEmber.cs`
//
// Other overrides: OnEnchant, EnchantDamageAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class TezcatarasEmber : EnchantmentModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Eternal));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Move));
//     protected override void OnEnchant()
//     {
//         Card.EnergyCost.UpgradeBy(-Card.EnergyCost.GetWithModifiers(CostModifiers.None));
//         Card.AddKeyword(CardKeyword.Eternal);
//     }
//     public override decimal EnchantDamageAdditive(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return DynamicVars.Damage.BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct TezcatarasEmber;

impl Hooks<CardUid> for TezcatarasEmber {}

impl EnchantmentBehavior for TezcatarasEmber {
    fn on_enchant(&self, g: &mut Game, card: CardUid) {
        // `Card.EnergyCost.UpgradeBy(-Card.EnergyCost.GetWithModifiers(CostModifiers.None))`
        let cost = card::cost_with_modifiers(g, card, false, false);
        g.card_mut(card).cost.upgrade_by(-cost);
        g.card_mut(card).add_keyword(Keywords::ETERNAL);
    }

    fn enchant_damage_additive(&self, _g: &Game, _card: CardUid, _original: Dec, props: ValueProp) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        enchantment_var(EnchantmentId::TezcatarasEmber, Var::Damage)
    }
}
