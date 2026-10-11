// PORT-STATUS: stub
//! `ParryPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ParryPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class ParryPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ParryPower;

impl Hooks<PowerRef> for ParryPower {}

impl PowerBehavior for ParryPower {
    fn ported(&self) -> bool {
        false
    }
}
