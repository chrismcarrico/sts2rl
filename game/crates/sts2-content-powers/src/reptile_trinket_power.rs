// PORT-STATUS: stub
//! `ReptileTrinketPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReptileTrinketPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class ReptileTrinketPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Relic<ReptileTrinket>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReptileTrinketPower;

impl Hooks<PowerRef> for ReptileTrinketPower {}

impl PowerBehavior for ReptileTrinketPower {
    fn ported(&self) -> bool {
        false
    }
}
