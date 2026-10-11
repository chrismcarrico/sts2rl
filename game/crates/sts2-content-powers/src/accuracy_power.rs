// PORT-STATUS: done
//! `AccuracyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AccuracyPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AccuracyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? card)
//     {
//         if (Owner != dealer)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         if (card == null)
//         {
//             return 0m;
//         }
//         if (!card.Tags.Contains(CardTag.Shiv))
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AccuracyPower;

hooks! { impl Hooks<PowerRef> for AccuracyPower {
    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if Some(me.owner) != dealer {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        let Some(card) = card_source else { return Dec::ZERO };
        if !crate::helpers_silent::is_shiv(g, card) {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }

}}

impl PowerBehavior for AccuracyPower {}
