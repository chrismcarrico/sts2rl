// PORT-STATUS: done
//! `InfestedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InfestedPower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InfestedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && Owner == target)
//         {
//             await Cmd.CustomScaledWait(deathAnimLength, deathAnimLength);
//             if (TestMode.IsOff)
//             {
//                 NRunMusicController.Instance.TriggerEliteSecondPhase();
//             }
//             for (int i = 0; i < 4; i++)
//             {
//                 Wriggler wriggler = (Wriggler)ModelDb.Monster<Wriggler>().ToMutable();
//                 wriggler.StartStunned = true;
//                 await CreatureCmd.Add(wriggler, CombatState, Owner.Side, PhrogParasiteElite.GetWrigglerSlotName(i));
//             }
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfestedPower;

/// `Wriggler.StartStunned`: monster state slot (`wriggler::START_STUNNED` in the monsters crate).
const WRIGGLER_START_STUNNED: usize = 0;

/// `PhrogParasiteElite.GetWrigglerSlotName(index)`: `"wriggler{index + 1}"`.
const WRIGGLER_SLOT_NAMES: [&str; 4] = ["wriggler1", "wriggler2", "wriggler3", "wriggler4"];

hooks! { impl Hooks<PowerRef> for InfestedPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && me.owner == target {
            for slot in WRIGGLER_SLOT_NAMES {
                // wriggler.StartStunned = true; CreatureCmd.Add(wriggler, CombatState, Owner.Side, slot)
                let side = cx.creature(me.owner).side;
                let wriggler = combat::create_creature(cx.g, MonsterId::Wriggler, side, Some(slot));
                cx.monster_mut(wriggler).state[WRIGGLER_START_STUNNED] = 1;
                CreatureCmd::add_created(cx, wriggler)?;
            }
        }
        Ok(())
    }

    fn should_stop_combat_from_ending(&self, _g: &Game, _me: PowerRef) -> bool {
        true
    }
}}

impl PowerBehavior for InfestedPower {}
