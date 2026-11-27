// PORT-STATUS: done
//! `CalcifyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CalcifyPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CalcifyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!(dealer?.Monster is Osty))
//         {
//             return 0m;
//         }
//         if (Owner != dealer.PetOwner?.Creature)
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
// MP-OK: `dealer.PetOwner?.Creature` is `pet_owner_creature`.

pub struct CalcifyPower;

hooks! { impl Hooks<PowerRef> for CalcifyPower {
    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        let Some(dealer) = dealer else { return Dec::ZERO };
        if g.creature(dealer).monster_id() != Some(MonsterId::Osty) {
            return Dec::ZERO;
        }
        if Some(me.owner) != g.pet_owner_creature(dealer) {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for CalcifyPower {}
