// PORT-STATUS: done
//! `PaperCutsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PaperCutsPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PaperCutsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && target.IsPlayer && props.IsPoweredAttack() && result.UnblockedDamage > 0)
//         {
//             await CreatureCmd.LoseMaxHp(choiceContext, target, Amount, isFromCard: false);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaperCutsPower;

hooks! { impl Hooks<PowerRef> for PaperCutsPower {
    fn after_damage_given(&self, cx: &mut Cx, me: PowerRef, dealer: Option<CreatureId>, result: &DamageResult, props: ValueProp, target: CreatureId, _card_source: Option<CardUid>) -> R {
        if dealer == Some(me.owner) && cx.creature(target).is_player && props.is_powered_attack() && result.unblocked_damage > 0 {
            let amount = cx.power(me).amount;
            CreatureCmd::lose_max_hp(cx, target, Dec::from_i32(amount), false)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PaperCutsPower {}
