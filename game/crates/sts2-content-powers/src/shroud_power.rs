// PORT-STATUS: done
//! `ShroudPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShroudPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShroudPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (applier == Owner && power is DoomPower)
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShroudPower;

hooks! { impl Hooks<PowerRef> for ShroudPower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, _amount: Dec, applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if applier == Some(me.owner) && cx.power(power).id == PowerId::DoomPower {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ShroudPower {}
