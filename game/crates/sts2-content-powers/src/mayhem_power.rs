// PORT-STATUS: done
//! `MayhemPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MayhemPower.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEntered
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MayhemPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterAutoPrePlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await CardPileCmd.AutoPlayFromDrawPile(choiceContext, Owner.Player, Amount, CardPilePosition.Top, forceExhaust: false);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MayhemPower;

hooks! { impl Hooks<PowerRef> for MayhemPower {
    fn after_auto_pre_play_phase_entered(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player) AutoPlayFromDrawPile(choiceContext, Owner.Player, ...)`
        if cx.player_of(me.owner) == Some(player) {
            let amount = cx.power(me).amount;
            CardPileCmd::auto_play_from_draw_pile(cx, player, amount, CardPilePosition::Top, false)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for MayhemPower {}
