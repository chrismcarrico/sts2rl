// PORT-STATUS: stub
//! `HelicalDartPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HelicalDartPower.cs`
//
// Hooks inherited from TemporaryDexterityPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class HelicalDartPower : TemporaryDexterityPower
// {
//     public override AbstractModel OriginModel => ModelDb.Relic<HelicalDart>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HelicalDartPower;

impl Hooks<PowerRef> for HelicalDartPower {}

impl PowerBehavior for HelicalDartPower {
    fn ported(&self) -> bool {
        false
    }
}
