// PORT-STATUS: stub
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

pub struct TezcatarasEmber;

impl Hooks<CardUid> for TezcatarasEmber {}

impl EnchantmentBehavior for TezcatarasEmber {
    fn ported(&self) -> bool {
        false
    }
}
