// PORT-STATUS: stub
//! `FeedingFrenzyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FeedingFrenzyPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FeedingFrenzyPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<FeedingFrenzy>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FeedingFrenzyPower;

impl Hooks<PowerRef> for FeedingFrenzyPower {}

impl PowerBehavior for FeedingFrenzyPower {
    fn ported(&self) -> bool {
        false
    }
}
