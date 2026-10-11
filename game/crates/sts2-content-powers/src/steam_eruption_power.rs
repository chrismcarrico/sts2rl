// PORT-STATUS: stub
//! `SteamEruptionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SteamEruptionPower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding, ShouldCreatureBeRemovedFromCombatAfterDeath
// Other overrides: Type, StackType, ShouldPowerBeRemovedAfterOwnerDeath
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SteamEruptionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Owner)
//         {
//             await ((WaterfallGiant)creature.Monster).TriggerAboutToBlowState();
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
//     public override bool ShouldCreatureBeRemovedFromCombatAfterDeath(Creature creature)
//     {
//         if (creature != Owner)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override bool ShouldPowerBeRemovedAfterOwnerDeath()
//     {
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SteamEruptionPower;

impl Hooks<PowerRef> for SteamEruptionPower {}

impl PowerBehavior for SteamEruptionPower {
    fn ported(&self) -> bool {
        false
    }
}
