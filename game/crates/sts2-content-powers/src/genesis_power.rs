// PORT-STATUS: done
//! `GenesisPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GenesisPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GenesisPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             Flash();
//             await PlayerCmd.GainStars(Amount, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GenesisPower;

hooks! { impl Hooks<PowerRef> for GenesisPower {
    fn after_energy_reset(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.player_of(me.owner) == Some(player) {
            let amount = Dec::from_i32(cx.power(me).amount);
            PlayerCmd::gain_stars(cx, player, amount)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for GenesisPower {}
