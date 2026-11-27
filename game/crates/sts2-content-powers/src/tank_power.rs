// PORT-STATUS: done
//! `TankPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TankPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TankPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         foreach (Creature item in CombatState.GetTeammatesOf(Owner))
//         {
//             if (item.IsAlive && item.IsPlayer && item != Owner)
//             {
//                 await PowerCmd.Apply<GuardedPower>(new ThrowingPlayerChoiceContext(), item, Amount, Owner, null);
//             }
//         }
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TankPower;

hooks! { impl Hooks<PowerRef> for TankPower {
    fn modify_damage_multiplicative(&self, _g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        dec!(2)
    }
}}

impl PowerBehavior for TankPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // MP: `foreach (Creature item in CombatState.GetTeammatesOf(Owner)) if (item.IsAlive && item.IsPlayer && item != Owner)`
        // (in single player this loop never applies anything).
        for item in cx.teammates_of(me.owner) {
            if cx.is_alive(item) && cx.creature(item).is_player && item != me.owner {
                let amount = Dec::from_i32(cx.power(me).amount);
                PowerCmd::apply(cx, PowerId::GuardedPower, item, amount, Some(me.owner), None)?;
            }
        }
        Ok(())
    }
}
