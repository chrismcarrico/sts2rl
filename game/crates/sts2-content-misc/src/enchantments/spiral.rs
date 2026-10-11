// PORT-STATUS: done
//! `Spiral` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Spiral.cs`
//
// Other overrides: CanEnchant, EnchantPlayCount
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Spiral : EnchantmentModel
// {
//     private const string _timesKey = "Times";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new IntVar("Times", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.ReplayDynamic, DynamicVars["Times"]));
//     public override bool CanEnchant(CardModel c)
//     {
//         if (base.CanEnchant(c) && c.Rarity == CardRarity.Basic)
//         {
//             if (!c.Tags.Contains(CardTag.Strike))
//             {
//                 return c.Tags.Contains(CardTag.Defend);
//             }
//             return true;
//         }
//         return false;
//     }
//     public override int EnchantPlayCount(int originalPlayCount)
//     {
//         return originalPlayCount + DynamicVars["Times"].IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Spiral;

impl Hooks<CardUid> for Spiral {}

impl EnchantmentBehavior for Spiral {
    fn can_enchant(&self, g: &Game, c: CardUid) -> bool {
        let card = g.card(c);
        if card.rarity() == CardRarity::Basic {
            if !card.tags().contains(Tags::STRIKE) {
                return card.tags().contains(Tags::DEFEND);
            }
            return true;
        }
        false
    }

    fn enchant_play_count(&self, _g: &Game, _card: CardUid, original: i32) -> i32 {
        original + enchantment_var(EnchantmentId::Spiral, Var::Times).trunc_i32()
    }
}
