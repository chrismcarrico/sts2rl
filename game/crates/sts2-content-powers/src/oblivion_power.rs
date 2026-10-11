// PORT-STATUS: stub
//! `OblivionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/OblivionPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class OblivionPower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.InstancedPerApplier;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (Applier?.Player == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Applier.Player)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value))
//         {
//             Flash();
//             await PowerCmd.Apply<DoomPower>(choiceContext, Owner, value, Applier, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Player)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OblivionPower;

impl Hooks<PowerRef> for OblivionPower {}

impl PowerBehavior for OblivionPower {
    fn ported(&self) -> bool {
        false
    }
}
