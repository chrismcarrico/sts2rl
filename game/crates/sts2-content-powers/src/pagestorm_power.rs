// PORT-STATUS: stub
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

impl Hooks<PowerRef> for PagestormPower {}

impl PowerBehavior for PagestormPower {
    fn ported(&self) -> bool {
        false
    }
}
