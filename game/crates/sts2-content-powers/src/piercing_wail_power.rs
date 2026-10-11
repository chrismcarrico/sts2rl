// PORT-STATUS: stub
//! `PiercingWailPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PiercingWailPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class PiercingWailPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<PiercingWail>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PiercingWailPower;

impl Hooks<PowerRef> for PiercingWailPower {}

impl PowerBehavior for PiercingWailPower {
    fn ported(&self) -> bool {
        false
    }
}
