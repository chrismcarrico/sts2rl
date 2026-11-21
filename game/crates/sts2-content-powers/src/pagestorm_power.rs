// PORT-STATUS: done
//! `PagestormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PagestormPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PagestormPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner.Creature == Owner && card.Keywords.Contains(CardKeyword.Ethereal))
//         {
//             Flash();
//             await CardPileCmd.Draw(choiceContext, Amount, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PagestormPower;

hooks! { impl Hooks<PowerRef> for PagestormPower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, card: CardUid, _from_hand_draw: bool) -> R {
        // MP: `card.Owner.Creature == Owner && card.Keywords.Contains(CardKeyword.Ethereal)`
        if cx.owner_creature(card) == me.owner && card::has_keyword(cx.g, card, Keywords::ETHEREAL) {
            let amount = Dec::from_i32(cx.power(me).amount);
            CardPileCmd::draw(cx, cx.owner(card), amount, false)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PagestormPower {}
