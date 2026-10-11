// PORT-STATUS: stub
//! `RupturePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RupturePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterDamageReceived, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RupturePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> playedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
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
//         if (CombatState.CurrentSide != Owner.Side)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().playedCards.Add(cardPlay.Card, 0);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage > 0 && CombatState.CurrentSide == Owner.Side)
//         {
//             if (cardSource == null || !GetInternalData<Data>().playedCards.ContainsKey(cardSource))
//             {
//                 await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//             }
//             else
//             {
//                 GetInternalData<Data>().playedCards[cardSource] += Amount;
//             }
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && GetInternalData<Data>().playedCards.Remove(cardPlay.Card, out var value))
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, value, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RupturePower;

impl Hooks<PowerRef> for RupturePower {}

impl PowerBehavior for RupturePower {
    fn ported(&self) -> bool {
        false
    }
}
