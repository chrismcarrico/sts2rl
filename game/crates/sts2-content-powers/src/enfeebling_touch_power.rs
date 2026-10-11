// PORT-STATUS: done
//! `EnfeeblingTouchPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EnfeeblingTouchPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class EnfeeblingTouchPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<EnfeeblingTouch>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(EnfeeblingTouchPower, StrengthPower, false);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
