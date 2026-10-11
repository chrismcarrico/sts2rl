// PORT-STATUS: done
//! `DarkShacklesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DarkShacklesPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class DarkShacklesPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<DarkShackles>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(DarkShacklesPower, StrengthPower, false);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
