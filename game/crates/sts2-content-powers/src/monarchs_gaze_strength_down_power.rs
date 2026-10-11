// PORT-STATUS: stub
//! `MonarchsGazeStrengthDownPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MonarchsGazeStrengthDownPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class MonarchsGazeStrengthDownPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<MonarchsGaze>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MonarchsGazeStrengthDownPower;

impl Hooks<PowerRef> for MonarchsGazeStrengthDownPower {}

impl PowerBehavior for MonarchsGazeStrengthDownPower {
    fn ported(&self) -> bool {
        false
    }
}
