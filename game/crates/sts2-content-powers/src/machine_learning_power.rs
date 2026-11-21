// PORT-STATUS: done
//! `MachineLearningPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MachineLearningPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MachineLearningPower : PowerModel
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
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MachineLearningPower;

hooks! { impl Hooks<PowerRef> for MachineLearningPower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.owner_of(me) != Some(player) {
            return count;
        }
        count + Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for MachineLearningPower {}
