// PORT-STATUS: done
//! `SpeedPotionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpeedPotionPower.cs`
//
// Hooks inherited from TemporaryDexterityPower: AfterPowerAmountChanged, AfterSideTurnEnd
// Other overrides: OriginModel
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class SpeedPotionPower : TemporaryDexterityPower
// {
//     public override AbstractModel OriginModel => ModelDb.Potion<SpeedPotion>();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

temporary_power!(SpeedPotionPower, DexterityPower, true);

// INHERITED(AfterPowerAmountChanged), INHERITED(AfterSideTurnEnd): implemented by `temporary_power!`.
