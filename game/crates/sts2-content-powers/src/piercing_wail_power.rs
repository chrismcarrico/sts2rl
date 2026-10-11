// PORT-STATUS: done
//! `PiercingWailPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PiercingWailPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class PiercingWailPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<PiercingWail>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(PiercingWailPower, StrengthPower, false);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
