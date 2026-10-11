// PORT-STATUS: done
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

temporary_power!(FeedingFrenzyPower, StrengthPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
