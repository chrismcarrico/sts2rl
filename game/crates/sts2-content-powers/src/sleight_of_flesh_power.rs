// PORT-STATUS: done
//! `SleightOfFleshPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SleightOfFleshPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SleightOfFleshPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => Array.Empty<DynamicVar>();
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (!(amount == 0m) && power.GetTypeForAmount(amount) == PowerType.Debuff && power.Owner.IsEnemy && applier == Owner && !(power is ITemporaryPower))
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, power.Owner, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SleightOfFleshPower;

hooks! { impl Hooks<PowerRef> for SleightOfFleshPower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if !(amount == Dec::ZERO)
            && crate::helpers_necrobinder::type_for_amount(cx.g, power, amount) == PowerType::Debuff
            && cx.creature(power.owner).is_enemy()
            && applier == Some(me.owner)
            // !(power is ITemporaryPower)
            && cx.power(power).id.def().base == PowerBase::None
        {
            let dmg = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage_one(cx, power.owner, dmg, ValueProp::UNPOWERED, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SleightOfFleshPower {}
