// PORT-STATUS: done
//! `SynchronizePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SynchronizePower.cs`
//
// Hooks inherited from TemporaryFocusPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class SynchronizePower : TemporaryFocusPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<Synchronize>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(SynchronizePower, FocusPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
