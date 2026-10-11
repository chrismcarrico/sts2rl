// PORT-STATUS: stub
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

pub struct TheHuntPower;

impl Hooks<PowerRef> for TheHuntPower {}

impl PowerBehavior for TheHuntPower {
    fn ported(&self) -> bool {
        false
    }
}
