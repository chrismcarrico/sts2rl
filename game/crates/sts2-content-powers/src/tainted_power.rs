// PORT-STATUS: done
//! `TaintedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TaintedPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TaintedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TaintedPower;

hooks! { impl Hooks<PowerRef> for TaintedPower {
    fn modify_damage_additive(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for TaintedPower {}
