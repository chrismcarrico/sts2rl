// PORT-STATUS: done
//! `HardToKillPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HardToKillPower.cs`
//
// Hooks overridden in C#: ModifyDamageCap, AfterModifyingDamageAmount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HardToKillPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageCap(Creature? target, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return decimal.MaxValue;
//         }
//         return Amount;
//     }
//     public override Task AfterModifyingDamageAmount(CardModel? cardSource)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HardToKillPower;

hooks! { impl Hooks<PowerRef> for HardToKillPower {
    fn modify_damage_cap(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Option<Dec> {
        if target != Some(me.owner) {
            return None;
        }
        Some(Dec::from_i32(g.power(me).amount))
    }
    // DROPPED(AfterModifyingDamageAmount): only `Flash()`.
}}

impl PowerBehavior for HardToKillPower {}
