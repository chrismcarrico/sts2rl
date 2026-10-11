// PORT-STATUS: done
//! `StockPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StockPower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StockPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && target == Owner && Amount > 0)
//         {
//             await Cmd.CustomScaledWait(deathAnimLength, deathAnimLength);
//             Axebot axebot = (Axebot)ModelDb.Monster<Axebot>().ToMutable();
//             axebot.ShouldPlaySpawnAnimation = true;
//             axebot.StockAmount = Amount - 1;
//             await CreatureCmd.TriggerAnim(await CreatureCmd.Add(axebot, CombatState, Owner.Side, Owner.SlotName), "respawn", 0f);
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::slot_name;

pub struct StockPower;

/// `Axebot._stockOverrideAmount.HasValue` (monster `state` slot).
const AXEBOT_HAS_STOCK_OVERRIDE: usize = 0;
/// `Axebot._stockOverrideAmount`
const AXEBOT_STOCK_OVERRIDE_AMOUNT: usize = 1;

hooks! { impl Hooks<PowerRef> for StockPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && target == me.owner && cx.power(me).amount > 0 {
            // Axebot axebot = ToMutable(); axebot.StockAmount = Amount - 1; (ShouldPlaySpawnAnimation is animation only)
            // CreatureCmd.Add(axebot, CombatState, Owner.Side, Owner.SlotName): the fields are set before the
            // creature is added, so the new Axebot's graph starts with BOOT_UP_MOVE.
            let side = cx.creature(me.owner).side;
            let slot = slot_name(cx.g, me.owner);
            let amount = cx.power(me).amount;
            let axebot = combat::create_creature(cx.g, MonsterId::Axebot, side, slot);
            let m = cx.monster_mut(axebot);
            m.state[AXEBOT_HAS_STOCK_OVERRIDE] = 1;
            m.state[AXEBOT_STOCK_OVERRIDE_AMOUNT] = amount - 1;
            assert!(hook::in_progress(cx.g), "Attempted to add a creature outside of combat.");
            CreatureCmd::add_created(cx, axebot)?;
        }
        Ok(())
    }

    fn should_stop_combat_from_ending(&self, _g: &Game, _me: PowerRef) -> bool {
        true
    }
}}

impl PowerBehavior for StockPower {}
