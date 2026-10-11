// PORT-STATUS: done
//! `AnticipatePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AnticipatePower.cs`
//
// Hooks inherited from TemporaryDexterityPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class AnticipatePower : TemporaryDexterityPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Anticipate>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(AnticipatePower, DexterityPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
