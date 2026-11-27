// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for ToolsOfTheTradePower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.owner_of(me) != Some(player) {
            return count;
        }
        count + Dec::from_i32(g.power(me).amount)
    }

    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            let amount = cx.power(me).amount;
            let list = CardSelectCmd::from_hand_for_discard(cx, player, Prefs::discard(amount), None, ModelRef::Power(me))?;
            if !list.is_empty() {
                CardCmd::discard_many(cx, &list)?;
            }
        }
        Ok(())
    }

}}

impl PowerBehavior for ToolsOfTheTradePower {}
