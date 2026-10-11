// PORT-STATUS: done
//! `FlameBarrierPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FlameBarrierPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FlameBarrierPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult _, ValueProp props, Creature? dealer, CardModel? __)
//     {
//         if (target == Owner && dealer != null && props.IsPoweredAttack())
//         {
//             await CreatureCmd.Damage(choiceContext, dealer, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (Owner.Side != side)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlameBarrierPower;

hooks! { impl Hooks<PowerRef> for FlameBarrierPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, _result: &DamageResult, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && props.is_powered_attack() {
            if let Some(dealer) = dealer {
                let amount = Dec::from_i32(cx.power(me).amount);
                CreatureCmd::damage_one(cx, dealer, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
            }
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if cx.creature(me.owner).side != side {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for FlameBarrierPower {}
