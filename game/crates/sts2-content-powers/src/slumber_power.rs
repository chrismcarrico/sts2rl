// PORT-STATUS: done
//! `SlumberPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SlumberPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterSideTurnEnd
// Other overrides: Type, StackType, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SlumberPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage != 0)
//         {
//             await PowerCmd.Decrement(this);
//             if (Amount <= 0)
//             {
//                 SlumberingBeetle slumberingBeetle = (SlumberingBeetle)Owner.Monster;
//                 await CreatureCmd.Stun(Owner, slumberingBeetle.WakeUpMove, "ROLL_OUT_MOVE");
//             }
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         SfxCmd.StopLoop("event:/sfx/enemy/enemy_attacks/slumbering_beetle/slumbering_beetle_sleep_loop");
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//             if (Amount <= 0)
//             {
//                 SlumberingBeetle slumberingBeetle = (SlumberingBeetle)Owner.Monster;
//                 await slumberingBeetle.WakeUpMove(Array.Empty<Creature>());
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlumberPower;

use crate::helpers_monsters_hive::{slumbering_beetle_wake_up_move, SLUMBERING_BEETLE_WAKE_UP_MOVE};

hooks! { impl Hooks<PowerRef> for SlumberPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage != 0 {
            PowerCmd::decrement(cx, me)?;
            if cx.power(me).amount <= 0 {
                // `(SlumberingBeetle)Owner.Monster`
                assert!(cx.creature(me.owner).monster_id() == Some(MonsterId::SlumberingBeetle), "InvalidCastException: SlumberingBeetle");
                monster::stun_internal_with(cx.g, me.owner, Some(SLUMBERING_BEETLE_WAKE_UP_MOVE), Some("ROLL_OUT_MOVE"));
            }
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
            if cx.power(me).amount <= 0 {
                assert!(cx.creature(me.owner).monster_id() == Some(MonsterId::SlumberingBeetle), "InvalidCastException: SlumberingBeetle");
                // `await slumberingBeetle.WakeUpMove(Array.Empty<Creature>())`
                slumbering_beetle_wake_up_move(cx, me.owner)?;
            }
        }
        Ok(())
    }
}}

// DROPPED: AfterRemoved: only stops the sleep SFX loop.
impl PowerBehavior for SlumberPower {}
