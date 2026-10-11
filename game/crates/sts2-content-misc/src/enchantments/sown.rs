// PORT-STATUS: stub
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

pub struct Sown;

impl Hooks<CardUid> for Sown {}

impl EnchantmentBehavior for Sown {
    fn ported(&self) -> bool {
        false
    }
}
