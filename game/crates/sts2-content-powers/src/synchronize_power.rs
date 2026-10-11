// PORT-STATUS: stub
//! `SynchronizePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SynchronizePower.cs`
//
// Hooks inherited from TemporaryFocusPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class SynchronizePower : TemporaryFocusPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Synchronize>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SynchronizePower;

impl Hooks<PowerRef> for SynchronizePower {}

impl PowerBehavior for SynchronizePower {
    fn ported(&self) -> bool {
        false
    }
}
