// PORT-STATUS: done
//! `FeelNoPainPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FeelNoPainPower.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FeelNoPainPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool _)
//     {
//         if (card.Owner.Creature == Owner)
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FeelNoPainPower;

hooks! { impl Hooks<PowerRef> for FeelNoPainPower {
    fn after_card_exhausted(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, _caused_by_ethereal: bool) -> R {
        // MP: `if (card.Owner.Creature == Owner)`
        if cx.owner_creature(_card) == me.owner {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for FeelNoPainPower {}
