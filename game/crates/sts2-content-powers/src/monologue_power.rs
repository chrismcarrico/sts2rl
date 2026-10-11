// PORT-STATUS: stub
//! `MonologuePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MonologuePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, DisplayAmount, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MonologuePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public const string strengthAppliedKey = "StrengthApplied";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType
//     {
//         get
//         {
//             if (DynamicVars["StrengthApplied"].IntValue != 0)
//             {
//                 return PowerStackType.Counter;
//             }
//             return PowerStackType.None;
//         }
//     }
//     public override int DisplayAmount => DynamicVars["StrengthApplied"].IntValue;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new DynamicVar("StrengthApplied", 0m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, DynamicVars.Strength.IntValue);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value))
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, value, Owner, null, silent: true);
//             DynamicVars["StrengthApplied"].BaseValue += (decimal)DynamicVars.Strength.IntValue;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, -DynamicVars["StrengthApplied"].BaseValue, Owner, null, silent: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MonologuePower;

impl Hooks<PowerRef> for MonologuePower {}

impl PowerBehavior for MonologuePower {
    fn ported(&self) -> bool {
        false
    }
}
