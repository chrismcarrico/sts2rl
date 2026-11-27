// PORT-STATUS: done
//! `Sown` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Sown.cs`
//
// Other overrides: HasExtraCardText, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Sown : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     public override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay? cardPlay)
//     {
//         if (Status == EnchantmentStatus.Normal)
//         {
//             await PlayerCmd.GainEnergy(Amount, Card.Owner);
//             Status = EnchantmentStatus.Disabled;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Sown;

impl Hooks<CardUid> for Sown {}

impl EnchantmentBehavior for Sown {
    fn on_play(&self, cx: &mut Cx, card: CardUid, _play: &CardPlay) -> R {
        // `Status == EnchantmentStatus.Normal`
        if !enchantment(cx.g, card).disabled {
            let amount = enchantment(cx.g, card).amount;
            PlayerCmd::gain_energy(cx, cx.owner(card), Dec::from_i32(amount))?;
            enchantment_mut(cx.g, card).disabled = true;
        }
        Ok(())
    }
}
