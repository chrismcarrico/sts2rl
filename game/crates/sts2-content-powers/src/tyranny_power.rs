// PORT-STATUS: done
//! `TyrannyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TyrannyPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TyrannyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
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
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         foreach (CardModel item in await CardSelectCmd.FromHand(choiceContext, player, new CardSelectorPrefs(CardSelectorPrefs.ExhaustSelectionPrompt, Amount), null, this))
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TyrannyPower;

hooks! { impl Hooks<PowerRef> for TyrannyPower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.player_of(me.owner) != Some(player) {
            return count;
        }
        count + Dec::from_i32(g.power(me).amount)
    }
    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(player) {
            return Ok(());
        }
        let amount = cx.power(me).amount;
        for item in CardSelectCmd::from_hand(cx, player, Prefs::exhaust(amount), None, ModelRef::Power(me))? {
            CardCmd::exhaust(cx, item, false)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for TyrannyPower {}
