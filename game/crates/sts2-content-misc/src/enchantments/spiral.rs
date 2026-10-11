// PORT-STATUS: stub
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

pub struct Spiral;

impl Hooks<CardUid> for Spiral {}

impl EnchantmentBehavior for Spiral {
    fn ported(&self) -> bool {
        false
    }
}
