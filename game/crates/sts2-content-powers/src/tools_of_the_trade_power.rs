// PORT-STATUS: stub
//! `ToolsOfTheTradePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ToolsOfTheTradePower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ToolsOfTheTradePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         return count + (decimal)Amount;
//     }
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             List<CardModel> list = (await CardSelectCmd.FromHandForDiscard(choiceContext, player, new CardSelectorPrefs(CardSelectorPrefs.DiscardSelectionPrompt, Amount), null, this)).ToList();
//             if (list.Count != 0)
//             {
//                 await CardCmd.Discard(choiceContext, list);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToolsOfTheTradePower;

impl Hooks<PowerRef> for ToolsOfTheTradePower {}

impl PowerBehavior for ToolsOfTheTradePower {
    fn ported(&self) -> bool {
        false
    }
}
