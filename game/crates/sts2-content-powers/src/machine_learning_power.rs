// PORT-STATUS: stub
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

impl Hooks<PowerRef> for MachineLearningPower {}

impl PowerBehavior for MachineLearningPower {
    fn ported(&self) -> bool {
        false
    }
}
