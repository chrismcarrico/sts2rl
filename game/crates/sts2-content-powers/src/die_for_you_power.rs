// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for DieForYouPower {
    fn modify_unblocked_damage_target(&self, g: &Game, me: PowerRef, target: CreatureId, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>) -> CreatureId {
        // Owner.PetOwner?.Creature
        let pet_owner = if g.creature(me.owner).is_pet { Some(CreatureId::PLAYER) } else { None };
        if Some(target) != pet_owner {
            return target;
        }
        if g.is_dead(me.owner) {
            return target;
        }
        if !props.is_powered_attack() {
            return target;
        }
        me.owner
    }

    fn should_allow_hitting(&self, g: &Game, _me: PowerRef, creature: CreatureId) -> bool {
        g.is_alive(creature)
    }

    fn should_creature_be_removed_from_combat_after_death(&self, _g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if creature != me.owner {
            return true;
        }
        false
    }
}}

impl PowerBehavior for DieForYouPower {
    fn should_power_be_removed_after_owner_death(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }
}
