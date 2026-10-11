// PORT-STATUS: stub
//! `Sharp` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Sharp.cs`
//
// Other overrides: ShowAmount, CanEnchantCardType, EnchantDamageAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Sharp : EnchantmentModel
// {
//     public override bool ShowAmount => true;
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Attack;
//     }
//     public override decimal EnchantDamageAdditive(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Sharp;

impl Hooks<CardUid> for Sharp {}

impl EnchantmentBehavior for Sharp {
    fn ported(&self) -> bool {
        false
    }
}
