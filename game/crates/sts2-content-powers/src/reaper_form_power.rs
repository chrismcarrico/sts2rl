// PORT-STATUS: done
//! `ReaperFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReaperFormPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReaperFormPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer != null && (dealer == Owner || dealer.PetOwner?.Creature == Owner) && props.IsPoweredAttack() && result.TotalDamage > 0)
//         {
//             await PowerCmd.Apply<DoomPower>(choiceContext, target, result.TotalDamage * Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `dealer.PetOwner?.Creature` is `pet_owner_creature`.

pub struct ReaperFormPower;

hooks! { impl Hooks<PowerRef> for ReaperFormPower {
    fn after_damage_given(&self, cx: &mut Cx, me: PowerRef, dealer: Option<CreatureId>, result: &DamageResult, props: ValueProp, target: CreatureId, _card_source: Option<CardUid>) -> R {
        let Some(dealer) = dealer else { return Ok(()) };
        if (dealer == me.owner || cx.g.pet_owner_creature(dealer) == Some(me.owner)) && props.is_powered_attack() && result.total_damage() > 0 {
            let amount = Dec::from_i32(result.total_damage() * cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::DoomPower, target, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ReaperFormPower {}
