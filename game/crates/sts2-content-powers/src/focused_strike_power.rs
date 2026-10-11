// PORT-STATUS: done
//! `FocusedStrikePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FocusedStrikePower.cs`
//
// Hooks inherited from TemporaryFocusPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FocusedStrikePower : TemporaryFocusPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<FocusedStrike>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(FocusedStrikePower, FocusPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
