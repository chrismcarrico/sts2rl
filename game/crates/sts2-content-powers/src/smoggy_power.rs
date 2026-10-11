// PORT-STATUS: stub
//! `SmoggyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SmoggyPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterCardEnteredCombat, AfterSideTurnEnd, ShouldPlay
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SmoggyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner || cardPlay.Card.Type != CardType.Skill)
//         {
//             return;
//         }
//         Flash();
//         IEnumerable<CardModel> allCards = Owner.Player.PlayerCombatState.AllCards;
//         foreach (CardModel item in allCards)
//         {
//             if (item.Type == CardType.Skill && item.Affliction == null)
//             {
//                 await CardCmd.Afflict<Smog>(item, 1m);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player && card.Affliction == null && card.Type == CardType.Skill && CombatManager.Instance.History.CardPlaysStarted.Any((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Type == CardType.Skill && e.CardPlay.Card.Owner.Creature == Owner))
//         {
//             await CardCmd.Afflict<Smog>(card, 1m);
//         }
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         IEnumerable<CardModel> enumerable = Owner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Affliction is Smog)
//             {
//                 CardCmd.ClearAffliction(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner != Owner.Player)
//         {
//             return true;
//         }
//         return !(card.Affliction is Smog);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SmoggyPower;

impl Hooks<PowerRef> for SmoggyPower {}

impl PowerBehavior for SmoggyPower {
    fn ported(&self) -> bool {
        false
    }
}
