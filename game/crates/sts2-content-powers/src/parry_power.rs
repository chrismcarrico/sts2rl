// PORT-STATUS: done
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

// No behaviour of its own: other classes only test for its presence / amount.
impl Hooks<PowerRef> for ParryPower {}

impl PowerBehavior for ParryPower {}
