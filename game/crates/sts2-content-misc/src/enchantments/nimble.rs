// PORT-STATUS: stub
//! `Nimble` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Nimble.cs`
//
// Other overrides: ShowAmount, CanEnchant, EnchantBlockAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Nimble : EnchantmentModel
// {
//     public override bool ShowAmount => true;
//     public override bool CanEnchant(CardModel card)
//     {
//         if (base.CanEnchant(card))
//         {
//             return card.GainsBlock;
//         }
//         return false;
//     }
//     public override decimal EnchantBlockAdditive(decimal originalBlock)
//     {
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Nimble;

impl Hooks<CardUid> for Nimble {}

impl EnchantmentBehavior for Nimble {
    fn ported(&self) -> bool {
        false
    }
}
