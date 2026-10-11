// PORT-STATUS: stub
//! `RingingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RingingPower.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterSideTurnEnd, ShouldPlay
// Other overrides: Type, StackType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RingingPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         IEnumerable<CardModel> allCards = Owner.Player.PlayerCombatState.AllCards;
//         foreach (CardModel item in allCards)
//         {
//             if (item.Affliction == null)
//             {
//                 await CardCmd.Afflict<Ringing>(item, 1m);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player && card.Affliction == null)
//         {
//             await CardCmd.Afflict<Ringing>(card, 1m);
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
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         IEnumerable<CardModel> enumerable = oldOwner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Affliction is Ringing)
//             {
//                 CardCmd.ClearAffliction(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return true;
//         }
//         if (!(card.Affliction is Ringing))
//         {
//             return true;
//         }
//         return !CombatManager.Instance.History.CardPlaysStarted.Any((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Owner.Creature == Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RingingPower;

impl Hooks<PowerRef> for RingingPower {}

impl PowerBehavior for RingingPower {
    fn ported(&self) -> bool {
        false
    }
}
