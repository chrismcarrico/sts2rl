// PORT-STATUS: stub
//! `EnfeeblingTouchPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EnfeeblingTouchPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class EnfeeblingTouchPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<EnfeeblingTouch>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EnfeeblingTouchPower;

impl Hooks<PowerRef> for EnfeeblingTouchPower {}

impl PowerBehavior for EnfeeblingTouchPower {
    fn ported(&self) -> bool {
        false
    }
}
