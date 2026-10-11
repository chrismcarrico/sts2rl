// PORT-STATUS: done
//! `MonarchsGazeStrengthDownPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MonarchsGazeStrengthDownPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class MonarchsGazeStrengthDownPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Card<MonarchsGaze>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(MonarchsGazeStrengthDownPower, StrengthPower, false);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
