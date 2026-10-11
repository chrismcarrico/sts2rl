// PORT-STATUS: done
//! `TheHuntPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TheHuntPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TheHuntPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// No hooks: a marker applied by `TheHunt`.

pub struct TheHuntPower;

impl Hooks<PowerRef> for TheHuntPower {}

impl PowerBehavior for TheHuntPower {}
