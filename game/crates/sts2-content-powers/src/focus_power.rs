// PORT-STATUS: stub
//! `FocusPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FocusPower.cs`
//
// Hooks overridden in C#: ModifyOrbValue
// Other overrides: Type, StackType, AllowNegative
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FocusPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool AllowNegative => true;
//     public override decimal ModifyOrbValue(OrbModel orb, decimal value)
//     {
//         if (Owner.Player != orb.Owner)
//         {
//             return value;
//         }
//         return Math.Max(value + (decimal)Amount, 0m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FocusPower;

impl Hooks<PowerRef> for FocusPower {}

impl PowerBehavior for FocusPower {
    fn ported(&self) -> bool {
        false
    }
}
