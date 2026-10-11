// PORT-STATUS: done
//! `StrengthPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StrengthPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType, AllowNegative
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StrengthPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool AllowNegative => true;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner != dealer)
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

pub struct StrengthPower;

hooks! { impl Hooks<PowerRef> for StrengthPower {
    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if Some(me.owner) != dealer {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for StrengthPower {}
