// PORT-STATUS: stub
//! `DieForYouPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DieForYouPower.cs`
//
// Hooks overridden in C#: ModifyUnblockedDamageTarget, ShouldAllowHitting, ShouldCreatureBeRemovedFromCombatAfterDeath
// Other overrides: Type, StackType, ShouldPlayVfx, ShouldPowerBeRemovedAfterOwnerDeath
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DieForYouPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldPlayVfx => false;
//     public override Creature ModifyUnblockedDamageTarget(Creature target, decimal _, ValueProp props, Creature? __)
//     {
//         if (target != Owner.PetOwner?.Creature)
//         {
//             return target;
//         }
//         if (Owner.IsDead)
//         {
//             return target;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return target;
//         }
//         return Owner;
//     }
//     public override bool ShouldAllowHitting(Creature creature)
//     {
//         return creature.IsAlive;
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

pub struct DieForYouPower;

impl Hooks<PowerRef> for DieForYouPower {}

impl PowerBehavior for DieForYouPower {
    fn ported(&self) -> bool {
        false
    }
}
