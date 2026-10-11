// PORT-STATUS: stub
//! `ChainsOfBindingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ChainsOfBindingPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn, BeforeCardPlayed, ShouldPlay, BeforeSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ChainsOfBindingPower : PowerModel
// {
//     private class Data
//     {
//         public bool boundCardPlayed;
//     }
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Bound>();
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner == Owner.Player && CombatState.CurrentSide == Owner.Side && ModelDb.Affliction<Bound>().CanAfflict(card))
//         {
//             int num = CombatManager.Instance.History.Entries.OfType<CardAfflictedEntry>().Count((CardAfflictedEntry e) => e.HappenedThisTurn(CombatState) && e.Actor == Owner && e.Affliction is Bound);
//             if (num < Amount)
//             {
//                 await CardCmd.AfflictAndPreview<Bound>(new _003C_003Ez__ReadOnlySingleElementList<CardModel>(card), Amount, CardPreviewStyle.None);
//             }
//         }
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         CardModel card = cardPlay.Card;
//         if (card.IsDupe)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!(card.Affliction is Bound))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().boundCardPlayed = true;
//         return Task.CompletedTask;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType autoPlayType)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return true;
//         }
//         if (!(card.Affliction is Bound))
//         {
//             return true;
//         }
//         return !GetInternalData<Data>().boundCardPlayed;
//     }
//     public override Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().boundCardPlayed = false;
//         IEnumerable<CardModel> enumerable = Owner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Affliction is Bound)
//             {
//                 CardCmd.ClearAffliction(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChainsOfBindingPower;

impl Hooks<PowerRef> for ChainsOfBindingPower {}

impl PowerBehavior for ChainsOfBindingPower {
    fn ported(&self) -> bool {
        false
    }
}
