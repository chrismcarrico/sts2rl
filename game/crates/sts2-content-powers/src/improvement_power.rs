// PORT-STATUS: stub
//! `ImprovementPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ImprovementPower.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ImprovementPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         List<CardModel> list = PileType.Deck.GetPile(Owner.Player).Cards.Where((CardModel c) => c.IsUpgradable).ToList();
//         for (int num = 0; num < Amount; num++)
//         {
//             if (list.Count == 0)
//             {
//                 break;
//             }
//             CardModel cardModel = Owner.Player.RunState.Rng.CombatCardSelection.NextItem(list);
//             list.Remove(cardModel);
//             CardCmd.Upgrade(cardModel);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ImprovementPower;

impl Hooks<PowerRef> for ImprovementPower {}

impl PowerBehavior for ImprovementPower {
    fn ported(&self) -> bool {
        false
    }
}
