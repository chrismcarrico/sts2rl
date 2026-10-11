// PORT-STATUS: done
//! `HotfixPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HotfixPower.cs`
//
// Hooks inherited from TemporaryFocusPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class HotfixPower : TemporaryFocusPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Hotfix>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(HotfixPower, FocusPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
