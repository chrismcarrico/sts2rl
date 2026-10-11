// PORT-STATUS: done
//! `SurprisePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SurprisePower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SurprisePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented || Owner != target)
//         {
//             return;
//         }
//         await CreatureCmd.Add<SneakyGremlin>(CombatState, "sneaky");
//         Creature fatGremlin = await CreatureCmd.Add<FatGremlin>(CombatState, "fat");
//         int totalStolen = 0;
//         foreach (ThieveryPower powerInstance in Owner.GetPowerInstances<ThieveryPower>())
//         {
//             int intValue = powerInstance.DynamicVars.Gold.IntValue;
//             totalStolen += intValue;
//             HeistPower heistPower = (HeistPower)ModelDb.Power<HeistPower>().ToMutable();
//             heistPower.Target = powerInstance.Target;
//             await PowerCmd.Apply(choiceContext, heistPower, fatGremlin, intValue, Owner, null);
//         }
//         if (totalStolen > 0 && CombatState.Encounter is GremlinMercNormal gremlinMercNormal)
//         {
//             gremlinMercNormal.MarkGoldStolen();
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SurprisePower;

/// `ThieveryPower.DynamicVars.Gold.BaseValue` as a delta over the canonical value (`ThieveryPower`'s data slot).
const THIEVERY_GOLD: usize = 0;
/// `GremlinMercNormal._goldWasStolen` (the encounter's `encounter_state` slot).
const ENCOUNTER_GOLD_WAS_STOLEN: usize = 0;

hooks! { impl Hooks<PowerRef> for SurprisePower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if was_removal_prevented || me.owner != creature {
            return Ok(());
        }
        CreatureCmd::add(cx, MonsterId::SneakyGremlin, Some("sneaky"))?;
        let fat_gremlin = CreatureCmd::add(cx, MonsterId::FatGremlin, Some("fat"))?;
        let mut total_stolen = 0;
        for power_instance in cx.get_power_instances(me.owner, PowerId::ThieveryPower) {
            let int_value = (cx.power_var(PowerId::ThieveryPower, Var::Gold) + Dec::from_i32(cx.power(power_instance).data[THIEVERY_GOLD])).trunc_i32();
            total_stolen += int_value;
            let heist_power = PowerCmd::new_instance(cx.g, PowerId::HeistPower, fat_gremlin);
            cx.power_mut(heist_power).target = cx.power(power_instance).target;
            PowerCmd::apply_instance(cx, heist_power, fat_gremlin, Dec::from_i32(int_value), Some(me.owner), None)?;
        }
        if total_stolen > 0 && cx.combat().encounter == Some(EncounterId::GremlinMercNormal) {
            // `gremlinMercNormal.MarkGoldStolen()`
            cx.combat_mut().encounter_state[ENCOUNTER_GOLD_WAS_STOLEN] = 1;
        }
        Ok(())
    }

    fn should_stop_combat_from_ending(&self, _g: &Game, _me: PowerRef) -> bool {
        true
    }
}}

impl PowerBehavior for SurprisePower {}
