// PORT-STATUS: done
//! `ReptileTrinketPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReptileTrinketPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class ReptileTrinketPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Relic<ReptileTrinket>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(ReptileTrinketPower, StrengthPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
