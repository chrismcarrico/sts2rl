// PORT-STATUS: done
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

/// `WaterfallGiant.IsAboutToBlow` (the giant's `IS_ABOUT_TO_BLOW` slot).
const GIANT_IS_ABOUT_TO_BLOW: usize = 2;

hooks! { impl Hooks<PowerRef> for SteamEruptionPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && creature == me.owner {
            // `((WaterfallGiant)creature.Monster).TriggerAboutToBlowState()`; this power is its only caller.
            cx.monster_mut(creature).state[GIANT_IS_ABOUT_TO_BLOW] = 1;
            CreatureCmd::set_max_and_current_hp(cx, creature, dec!(999999999))?;
            cx.creature_mut(creature).hp_display = HpDisplay::InfiniteWithoutNumbers;
            // `SetMoveImmediate(AboutToBlowState, forceTransition: true)`
            monster::set_move_immediate_by_id(cx.g, creature, "ABOUT_TO_BLOW_MOVE", true);
        }
        Ok(())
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

impl PowerBehavior for SteamEruptionPower {
    fn should_power_be_removed_after_owner_death(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }
}
