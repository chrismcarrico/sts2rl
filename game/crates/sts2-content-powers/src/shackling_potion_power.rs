// PORT-STATUS: done
//! `ShacklingPotionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShacklingPotionPower.cs`
//
// Hooks inherited from TemporaryStrengthPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel, IsPositive
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class ShacklingPotionPower : TemporaryStrengthPower
// {
//     public override AbstractModel OriginModel => ModelDb.Potion<ShacklingPotion>();
//     protected override bool IsPositive => false;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(ShacklingPotionPower, StrengthPower, false);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
