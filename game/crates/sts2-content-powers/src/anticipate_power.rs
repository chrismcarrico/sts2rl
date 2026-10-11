// PORT-STATUS: stub
//! `AnticipatePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AnticipatePower.cs`
//
// Hooks inherited from TemporaryDexterityPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class AnticipatePower : TemporaryDexterityPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Anticipate>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AnticipatePower;

impl Hooks<PowerRef> for AnticipatePower {}

impl PowerBehavior for AnticipatePower {
    fn ported(&self) -> bool {
        false
    }
}
