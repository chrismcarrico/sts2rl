// PORT-STATUS: done
//! `MindRotPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MindRotPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterModifyingHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MindRotPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         return Math.Max(0m, count - (decimal)Amount);
//     }
//     public override Task AfterModifyingHandDraw()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MindRotPower;

// DROPPED(AfterModifyingHandDraw): only `Flash()`.
hooks! { impl Hooks<PowerRef> for MindRotPower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.player_of(me.owner) != Some(player) {
            return count;
        }
        Dec::ZERO.max(count - Dec::from_i32(g.power(me).amount))
    }
}}

impl PowerBehavior for MindRotPower {}
