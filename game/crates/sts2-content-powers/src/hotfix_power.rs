// PORT-STATUS: stub
//! `HotfixPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HotfixPower.cs`
//
// Hooks inherited from TemporaryFocusPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class HotfixPower : TemporaryFocusPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Hotfix>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HotfixPower;

impl Hooks<PowerRef> for HotfixPower {}

impl PowerBehavior for HotfixPower {
    fn ported(&self) -> bool {
        false
    }
}
