// PORT-STATUS: done
//! `CoordinatePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CoordinatePower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class CoordinatePower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Coordinate>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(CoordinatePower, StrengthPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
