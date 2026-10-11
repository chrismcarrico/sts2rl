// PORT-STATUS: done
//! `MonarchsGazePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MonarchsGazePower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MonarchsGazePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult _, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && props.IsPoweredAttack())
//         {
//             await PowerCmd.Apply<MonarchsGazeStrengthDownPower>(choiceContext, target, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MonarchsGazePower;

hooks! { impl Hooks<PowerRef> for MonarchsGazePower {
    fn after_damage_given(&self, cx: &mut Cx, me: PowerRef, dealer: Option<CreatureId>, _result: &DamageResult, props: ValueProp, target: CreatureId, _card_source: Option<CardUid>) -> R {
        if dealer == Some(me.owner) && props.is_powered_attack() {
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::MonarchsGazeStrengthDownPower, target, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for MonarchsGazePower {}
