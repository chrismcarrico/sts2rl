// PORT-STATUS: done
//! `AsleepPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AsleepPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, BeforeSideTurnEndVeryEarly, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AsleepPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage != 0)
//         {
//             if (Owner.HasPower<PlatingPower>())
//             {
//                 await PowerCmd.Remove(Owner.GetPower<PlatingPower>());
//             }
//             LagavulinMatriarch monster = (LagavulinMatriarch)Owner.Monster;
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_awaken");
//             await CreatureCmd.TriggerAnim(Owner, "Wake", 0.6f);
//             monster.IsAwake = true;
//             await CreatureCmd.Stun(Owner, monster.WakeUpMove, "SLASH_MOVE");
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override async Task BeforeSideTurnEndVeryEarly(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner) && Amount <= 1 && Owner.HasPower<PlatingPower>())
//         {
//             await PowerCmd.Remove(Owner.GetPower<PlatingPower>());
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//             if (Amount <= 0)
//             {
//                 LagavulinMatriarch lagavulinMatriarch = (LagavulinMatriarch)Owner.Monster;
//                 await lagavulinMatriarch.WakeUpMove(Array.Empty<Creature>());
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AsleepPower;

use sts2_core::shared::monsters::lagavulin_matriarch::{IS_AWAKE as MATRIARCH_IS_AWAKE, WAKE_UP_MOVE as MATRIARCH_WAKE_UP_MOVE};

hooks! { impl Hooks<PowerRef> for AsleepPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage != 0 {
            if let Some(plating) = cx.get_power(me.owner, PowerId::PlatingPower) {
                PowerCmd::remove(cx, plating)?;
            }
            // `monster.IsAwake = true`
            cx.monster_mut(me.owner).state[MATRIARCH_IS_AWAKE] = 1;
            // `CreatureCmd.Stun(Owner, monster.WakeUpMove, "SLASH_MOVE")`
            monster::stun_internal_with(cx.g, me.owner, Some(MATRIARCH_WAKE_UP_MOVE), Some("SLASH_MOVE"));
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

    fn before_side_turn_end_very_early(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) && cx.power(me).amount <= 1 {
            if let Some(plating) = cx.get_power(me.owner, PowerId::PlatingPower) {
                PowerCmd::remove(cx, plating)?;
            }
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
            if cx.power(me).amount <= 0 {
                // `lagavulinMatriarch.WakeUpMove(Array.Empty<Creature>())`: besides SFX/animation it only sets IsAwake.
                if cx.monster(me.owner).state[MATRIARCH_IS_AWAKE] == 0 {
                    cx.monster_mut(me.owner).state[MATRIARCH_IS_AWAKE] = 1;
                }
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for AsleepPower {}
