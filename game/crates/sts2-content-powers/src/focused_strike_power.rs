// PORT-STATUS: stub
//! `FocusedStrikePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FocusedStrikePower.cs`
//
// Hooks inherited from TemporaryFocusPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FocusedStrikePower : TemporaryFocusPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<FocusedStrike>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FocusedStrikePower;

impl Hooks<PowerRef> for FocusedStrikePower {}

impl PowerBehavior for FocusedStrikePower {
    fn ported(&self) -> bool {
        false
    }
}
