// PORT-STATUS: stub
//! `HistoryCourse` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HistoryCourse.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HistoryCourse : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override async Task AfterAutoPrePlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner || Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             return;
//         }
//         CardModel cardModel = CombatManager.Instance.History.CardPlaysFinished.LastOrDefault((CardPlayFinishedEntry e) =>
//         {
//             bool flag = e.CardPlay.Card.Owner == Owner && e.HappenedLastPlayerTurn(Owner);
//             bool flag2 = flag;
//             if (flag2)
//             {
//                 CardType type = e.CardPlay.Card.Type;
//                 bool flag3 = (uint)(type - 1) <= 1u;
//                 flag2 = flag3;
//             }
//             return flag2 && !e.CardPlay.Card.IsDupe;
//         })?.CardPlay.Card;
//         if (cardModel != null)
//         {
//             Flash();
//             await CardCmd.AutoPlay(choiceContext, cardModel.CreateDupe(), null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HistoryCourse;

impl Hooks<RelicRef> for HistoryCourse {}

impl RelicBehavior for HistoryCourse {
    fn ported(&self) -> bool {
        false
    }
}
