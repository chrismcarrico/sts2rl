// PORT-STATUS: done
//! `ViciousPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ViciousPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ViciousPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (!(amount <= 0m) && applier == Owner && power is VulnerablePower)
//         {
//             Flash();
//             await CardPileCmd.Draw(choiceContext, Amount, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ViciousPower;

hooks! { impl Hooks<PowerRef> for ViciousPower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if !(amount <= Dec::ZERO) && applier == Some(me.owner) && cx.power(power).id == PowerId::VulnerablePower {
            let amount = Dec::from_i32(cx.power(me).amount);
            CardPileCmd::draw(cx, PlayerId::SOLO, amount, false)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ViciousPower {}
