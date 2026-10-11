// PORT-STATUS: done
//! `CrushUnderPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CrushUnderPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class CrushUnderPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<CrushUnder>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(CrushUnderPower, StrengthPower, false);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
