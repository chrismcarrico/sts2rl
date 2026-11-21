// PORT-STATUS: done
//! `Swift` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Swift.cs`
//
// Other overrides: HasExtraCardText, ShowAmount, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Swift : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     public override bool ShowAmount => true;
//     public override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay? cardPlay)
//     {
//         if (Status == EnchantmentStatus.Normal)
//         {
//             await CardPileCmd.Draw(choiceContext, Amount, Card.Owner);
//             Status = EnchantmentStatus.Disabled;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Swift;

impl Hooks<CardUid> for Swift {}

impl EnchantmentBehavior for Swift {
    fn on_play(&self, cx: &mut Cx, card: CardUid, _play: &CardPlay) -> R {
        // `Status == EnchantmentStatus.Normal`
        if !enchantment(cx.g, card).disabled {
            let amount = enchantment(cx.g, card).amount;
            CardPileCmd::draw(cx, cx.owner(card), Dec::from_i32(amount), false)?;
            enchantment_mut(cx.g, card).disabled = true;
        }
        Ok(())
    }
}
