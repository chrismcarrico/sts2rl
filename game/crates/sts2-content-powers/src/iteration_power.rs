// PORT-STATUS: stub
//! `IterationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/IterationPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class IterationPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner.Creature == Owner && card.Type == CardType.Status)
//         {
//             int num = CombatManager.Instance.History.Entries.OfType<CardDrawnEntry>().Count((CardDrawnEntry e) => e.HappenedThisTurn(CombatState) && e.Actor == Owner && e.Card.Type == CardType.Status);
//             if (num <= 1)
//             {
//                 Flash();
//                 await CardPileCmd.Draw(choiceContext, Amount, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IterationPower;

impl Hooks<PowerRef> for IterationPower {}

impl PowerBehavior for IterationPower {
    fn ported(&self) -> bool {
        false
    }
}
