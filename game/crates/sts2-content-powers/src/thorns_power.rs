// PORT-STATUS: done
//! `ThornsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ThornsPower.cs`
//
// Hooks overridden in C#: BeforeDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ThornsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeDamageReceived(PlayerChoiceContext choiceContext, Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && dealer != null && (props.IsPoweredAttack() || cardSource is Omnislice))
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, dealer, Amount, ValueProp.Unpowered | ValueProp.SkipHurtAnim, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThornsPower;

hooks! { impl Hooks<PowerRef> for ThornsPower {
    fn before_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R {
        if target != me.owner {
            return Ok(());
        }
        let Some(dealer) = dealer else { return Ok(()) };
        if props.is_powered_attack() || card_source.is_some_and(|c| cx.card(c).id == CardId::Omnislice) {
            let amount = cx.power(me).amount;
            CreatureCmd::damage_one(cx, dealer, Dec::from_i32(amount), ValueProp::UNPOWERED | ValueProp::SKIP_HURT_ANIM, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ThornsPower {}
