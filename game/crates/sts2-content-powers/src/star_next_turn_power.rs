// PORT-STATUS: done
//! `StarNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StarNextTurnPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StarNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await PlayerCmd.GainStars(Amount, player);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StarNextTurnPower;

hooks! { impl Hooks<PowerRef> for StarNextTurnPower {
    fn after_energy_reset(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.player_of(me.owner) == Some(player) {
            let amount = Dec::from_i32(cx.power(me).amount);
            PlayerCmd::gain_stars(cx, player, amount)?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for StarNextTurnPower {}
