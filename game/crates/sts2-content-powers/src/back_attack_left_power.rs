// PORT-STATUS: done
//! `BackAttackLeftPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BackAttackLeftPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BackAttackLeftPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BackAttackLeftPower;

// A marker power: `SurroundedPower` reads its presence on the dealer.
impl Hooks<PowerRef> for BackAttackLeftPower {}

impl PowerBehavior for BackAttackLeftPower {}
