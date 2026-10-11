// PORT-STATUS: done
//! `FanOfKnivesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FanOfKnivesPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FanOfKnivesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FanOfKnivesPower;

// No behaviour of its own: other classes only test for its presence / amount.
impl Hooks<PowerRef> for FanOfKnivesPower {}

impl PowerBehavior for FanOfKnivesPower {}
