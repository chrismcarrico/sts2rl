// PORT-STATUS: stub
//! `AfterimagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AfterimagePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AfterimagePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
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
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value) && value > 0)
//         {
//             await CreatureCmd.GainBlock(Owner, value, ValueProp.Unpowered, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AfterimagePower;

impl Hooks<PowerRef> for AfterimagePower {}

impl PowerBehavior for AfterimagePower {
    fn ported(&self) -> bool {
        false
    }
}
