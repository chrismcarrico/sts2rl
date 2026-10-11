// PORT-STATUS: stub
//! `DyingStarPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DyingStarPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class DyingStarPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<DyingStar>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DyingStarPower;

impl Hooks<PowerRef> for DyingStarPower {}

impl PowerBehavior for DyingStarPower {
    fn ported(&self) -> bool {
        false
    }
}
