// PORT-STATUS: done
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

// DROPPED(BeforeCardPlayed): Flash only.
// MP-OK: BeforeCardPlayed's `cardPlay.Card.Owner != Owner` guard only guards that Flash.

hooks! { impl Hooks<RelicRef> for ChemicalX {
    fn modify_x_value(&self, g: &Game, me: RelicRef, card: CardUid, original_value: i32) -> i32 {
        // MP: `if (Owner != card.Owner) return originalValue;`
        if g.owner(me) != g.card(card).owner {
            return original_value;
        }
        original_value + g.relic_var(RelicId::ChemicalX, Var::Increase).trunc_i32()
    }
}}

impl RelicBehavior for ChemicalX {}
