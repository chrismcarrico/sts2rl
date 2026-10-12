// PORT-STATUS: done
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

use crate::helpers_misc::*;

pub struct Nimble;

impl Hooks<CardUid> for Nimble {}

impl EnchantmentBehavior for Nimble {
    fn can_enchant(&self, g: &Game, card: CardUid) -> bool {
        // `card.GainsBlock` (dynamic for a few cards, e.g. Mad Science)
        card_b(g.card(card).id).gains_block(g, card)
    }

    fn enchant_block_additive(&self, g: &Game, card: CardUid, _original: Dec) -> Dec {
        Dec::from_i32(enchantment(g, card).amount)
    }
}
