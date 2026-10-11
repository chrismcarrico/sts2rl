// PORT-STATUS: done
//! `EnvenomPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EnvenomPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EnvenomPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && props.IsPoweredAttack() && result.UnblockedDamage > 0)
//         {
//             await PowerCmd.Apply<PoisonPower>(choiceContext, target, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EnvenomPower;

hooks! { impl Hooks<PowerRef> for EnvenomPower {
    fn after_damage_given(&self, cx: &mut Cx, me: PowerRef, dealer: Option<CreatureId>, result: &DamageResult, props: ValueProp, target: CreatureId, _card_source: Option<CardUid>) -> R {
        if dealer == Some(me.owner) && props.is_powered_attack() && result.unblocked_damage > 0 {
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::PoisonPower, target, amount, Some(me.owner), None)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for EnvenomPower {}
