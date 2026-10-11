// PORT-STATUS: stub
//! `ShacklingPotionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShacklingPotionPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class ShacklingPotionPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Potion<ShacklingPotion>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShacklingPotionPower;

impl Hooks<PowerRef> for ShacklingPotionPower {}

impl PowerBehavior for ShacklingPotionPower {
    fn ported(&self) -> bool {
        false
    }
}
