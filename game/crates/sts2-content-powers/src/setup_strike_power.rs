// PORT-STATUS: stub
//! `SetupStrikePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SetupStrikePower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class SetupStrikePower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<SetupStrike>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SetupStrikePower;

impl Hooks<PowerRef> for SetupStrikePower {}

impl PowerBehavior for SetupStrikePower {
    fn ported(&self) -> bool {
        false
    }
}
