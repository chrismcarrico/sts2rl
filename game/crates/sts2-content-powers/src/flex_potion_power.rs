// PORT-STATUS: stub
//! `FlexPotionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FlexPotionPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FlexPotionPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Potion<FlexPotion>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlexPotionPower;

impl Hooks<PowerRef> for FlexPotionPower {}

impl PowerBehavior for FlexPotionPower {
    fn ported(&self) -> bool {
        false
    }
}
