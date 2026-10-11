// PORT-STATUS: stub
//! `ManglePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ManglePower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class ManglePower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Mangle>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ManglePower;

impl Hooks<PowerRef> for ManglePower {}

impl PowerBehavior for ManglePower {
    fn ported(&self) -> bool {
        false
    }
}
