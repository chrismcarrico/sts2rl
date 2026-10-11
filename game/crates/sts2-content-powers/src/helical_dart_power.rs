// PORT-STATUS: done
//! `HelicalDartPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HelicalDartPower.cs`
//
// Hooks inherited from TemporaryDexterityPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class HelicalDartPower : TemporaryDexterityPower
// {
//     public override AbstractModel OriginModel => ModelDb.Relic<HelicalDart>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(HelicalDartPower, DexterityPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
