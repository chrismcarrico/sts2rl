// PORT-STATUS: done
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

// DROPPED(AfterModifyingOrbPassiveTriggerCount): only `Flash()`.
hooks! { impl Hooks<RelicRef> for GoldPlatedCables {
    fn modify_orb_passive_trigger_counts(&self, g: &Game, _me: RelicRef, orb: OrbRef, trigger_count: i32) -> i32 {
        // MP: `if (orb.Owner != Owner) return triggerCount;`
        let owner = g.owner(_me);
        if g.owner(orb) != owner {
            return trigger_count;
        }
        // `orb != Owner.PlayerCombatState.OrbQueue.Orbs[0]` (C# would throw on an empty queue; here that is "not the first orb").
        if g.pc(owner).orbs.first().map(|o| o.uid) != Some(orb) {
            return trigger_count;
        }
        trigger_count + 1
    }
}}

impl RelicBehavior for GoldPlatedCables {}
