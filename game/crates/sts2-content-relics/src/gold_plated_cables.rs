// PORT-STATUS: stub
//! `GoldPlatedCables` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GoldPlatedCables.cs`
//
// Hooks overridden in C#: ModifyOrbPassiveTriggerCounts, AfterModifyingOrbPassiveTriggerCount
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GoldPlatedCables : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override int ModifyOrbPassiveTriggerCounts(OrbModel orb, int triggerCount)
//     {
//         if (orb.Owner != Owner)
//         {
//             return triggerCount;
//         }
//         if (orb != Owner.PlayerCombatState.OrbQueue.Orbs[0])
//         {
//             return triggerCount;
//         }
//         return triggerCount + 1;
//     }
//     public override Task AfterModifyingOrbPassiveTriggerCount(OrbModel orb)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GoldPlatedCables;

impl Hooks<RelicRef> for GoldPlatedCables {}

impl RelicBehavior for GoldPlatedCables {
    fn ported(&self) -> bool {
        false
    }
}
