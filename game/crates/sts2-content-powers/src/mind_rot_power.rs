// PORT-STATUS: stub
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

impl Hooks<PowerRef> for MindRotPower {}

impl PowerBehavior for MindRotPower {
    fn ported(&self) -> bool {
        false
    }
}
