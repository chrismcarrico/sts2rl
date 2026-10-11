// PORT-STATUS: done
//! `LeadershipPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/LeadershipPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class LeadershipPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner == dealer)
//         {
//             return 0m;
//         }
//         if (Owner.Side != dealer.Side)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LeadershipPower;

hooks! { impl Hooks<PowerRef> for LeadershipPower {
    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if Some(me.owner) == dealer {
            return Dec::ZERO;
        }
        // `Owner.Side != dealer.Side`: the C# dereferences a null dealer here (it would throw); treated as "no bonus".
        let Some(dealer) = dealer else { return Dec::ZERO };
        if g.creature(me.owner).side != g.creature(dealer).side {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for LeadershipPower {}
