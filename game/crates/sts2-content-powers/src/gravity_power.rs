// PORT-STATUS: stub
//! `GravityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GravityPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GravityPower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value);
//         if (value > 0)
//         {
//             await CreatureCmd.Damage(choiceContext, Owner.CombatState.HittableEnemies, value, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GravityPower;

impl Hooks<PowerRef> for GravityPower {}

impl PowerBehavior for GravityPower {
    fn ported(&self) -> bool {
        false
    }
}
