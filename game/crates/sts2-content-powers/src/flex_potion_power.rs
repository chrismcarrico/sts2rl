// PORT-STATUS: done
//! `FlexPotionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FlexPotionPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FlexPotionPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Potion<FlexPotion>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(FlexPotionPower, StrengthPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
