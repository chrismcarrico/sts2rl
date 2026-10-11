// PORT-STATUS: done
//! `BackAttackRightPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BackAttackRightPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BackAttackRightPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BackAttackRightPower;

// A marker power: `SurroundedPower` reads its presence on the dealer.
impl Hooks<PowerRef> for BackAttackRightPower {}

impl PowerBehavior for BackAttackRightPower {}
