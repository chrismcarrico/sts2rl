// PORT-STATUS: stub
//! `WellLaidPlansPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/WellLaidPlansPower.cs`
//
// Hooks overridden in C#: BeforeFlushLate
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class WellLaidPlansPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeFlushLate(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player || !Hook.ShouldFlush(player.Creature.CombatState, player))
//         {
//             return;
//         }
//         List<CardModel> list = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 0, Amount), context: choiceContext, player: Owner.Player, filter: RetainFilter, source: this)).ToList();
//         if (list.Count == 0)
//         {
//             return;
//         }
//         foreach (CardModel item in list)
//         {
//             item.GiveSingleTurnRetain();
//         }
//     }
//     private bool RetainFilter(CardModel card)
//     {
//         return !card.ShouldRetainThisTurn;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WellLaidPlansPower;

impl Hooks<PowerRef> for WellLaidPlansPower {}

impl PowerBehavior for WellLaidPlansPower {
    fn ported(&self) -> bool {
        false
    }
}
