// PORT-STATUS: stub
//! `Instinct` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Instinct.cs`
//
// Other overrides: CanEnchantCardType, EnchantDamageMultiplicative
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Instinct : EnchantmentModel
// {
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Attack;
//     }
//     public override decimal EnchantDamageMultiplicative(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Instinct;

impl Hooks<CardUid> for Instinct {}

impl EnchantmentBehavior for Instinct {
    fn ported(&self) -> bool {
        false
    }
}
