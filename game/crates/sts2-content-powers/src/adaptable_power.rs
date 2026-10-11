// PORT-STATUS: stub
//! `AdaptablePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AdaptablePower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldAllowHitting, ShouldStopCombatFromEnding, ShouldCreatureBeRemovedFromCombatAfterDeath
// Other overrides: Type, StackType, InitInternalData, ShouldPowerBeRemovedAfterOwnerDeath
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AdaptablePower : PowerModel
// {
//     private class Data
//     {
//         public bool isReviving;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     private bool IsReviving => GetInternalData<Data>().isReviving;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public void DoRevive()
//     {
//         GetInternalData<Data>().isReviving = false;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Owner && creature.Monster is TestSubject testSubject)
//         {
//             GetInternalData<Data>().isReviving = true;
//             await testSubject.TriggerDeadState();
//         }
//     }
//     public override bool ShouldAllowHitting(Creature creature)
//     {
//         if (creature != Owner)
//         {
//             return true;
//         }
//         return !IsReviving;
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

pub struct AdaptablePower;

impl Hooks<PowerRef> for AdaptablePower {}

impl PowerBehavior for AdaptablePower {
    fn ported(&self) -> bool {
        false
    }
}
