// PORT-STATUS: stub
//! `VitruvianMinion` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VitruvianMinion.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, ModifyBlockMultiplicative
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VitruvianMinion : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 1m;
//         }
//         if (!cardSource.Tags.Contains(CardTag.Minion))
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 1m;
//         }
//         if (!cardSource.Tags.Contains(CardTag.Minion))
//         {
//             return 1m;
//         }
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VitruvianMinion;

impl Hooks<RelicRef> for VitruvianMinion {}

impl RelicBehavior for VitruvianMinion {
    fn ported(&self) -> bool {
        false
    }
}
