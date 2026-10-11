// PORT-STATUS: stub
//! `ChemicalX` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ChemicalX.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, ModifyXValue
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ChemicalX : RelicModel
// {
//     private const string _increaseKey = "Increase";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Increase", 2m));
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!cardPlay.Card.EnergyCost.CostsX && !cardPlay.Card.HasStarCostX)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override int ModifyXValue(CardModel card, int originalValue)
//     {
//         if (Owner != card.Owner)
//         {
//             return originalValue;
//         }
//         return originalValue + DynamicVars["Increase"].IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChemicalX;

impl Hooks<RelicRef> for ChemicalX {}

impl RelicBehavior for ChemicalX {
    fn ported(&self) -> bool {
        false
    }
}
