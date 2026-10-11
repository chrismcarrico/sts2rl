// PORT-STATUS: stub
//! `CalamityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CalamityPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CalamityPower : PowerModel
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
//         if (cardPlay.Card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var _))
//         {
//             return;
//         }
//         List<CardModel> list = CardFactory.GetForCombat(Owner.Player, from c in Owner.Player.Character.CardPool.GetUnlockedCards(Owner.Player.UnlockState, Owner.Player.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c, Amount, Owner.Player.RunState.Rng.CombatCardGeneration).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Hand, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CalamityPower;

impl Hooks<PowerRef> for CalamityPower {}

impl PowerBehavior for CalamityPower {
    fn ported(&self) -> bool {
        false
    }
}
