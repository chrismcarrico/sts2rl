// PORT-STATUS: done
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

/// `Data.isReviving` (`DoRevive()`, called by `TestSubject.RespawnMove`, clears it).
pub const IS_REVIVING: usize = 0;

/// `TestSubject.DeadState`'s id.
const TEST_SUBJECT_RESPAWN_MOVE: &str = "RESPAWN_MOVE";

hooks! { impl Hooks<PowerRef> for AdaptablePower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && creature == me.owner && cx.creature(creature).monster_id() == Some(MonsterId::TestSubject) {
            cx.power_mut(me).data[IS_REVIVING] = 1;
            // testSubject.TriggerDeadState(): SetMoveImmediate(DeadState, forceTransition: true).
            // DROPPED: RunState.ExtraFields.TestSubjectKills++ (only feeds the monster's title), animation, music.
            monster::set_move_immediate_by_id(cx.g, creature, TEST_SUBJECT_RESPAWN_MOVE, true);
        }
        Ok(())
    }

    fn should_allow_hitting(&self, g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if creature != me.owner {
            return true;
        }
        g.power(me).data[IS_REVIVING] == 0
    }

    fn should_stop_combat_from_ending(&self, _g: &Game, _me: PowerRef) -> bool {
        true
    }

    fn should_creature_be_removed_from_combat_after_death(&self, _g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if creature != me.owner {
            return true;
        }
        false
    }
}}

impl PowerBehavior for AdaptablePower {
    fn should_power_be_removed_after_owner_death(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }
}
