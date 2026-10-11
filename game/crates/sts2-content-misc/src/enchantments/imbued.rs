// PORT-STATUS: stub
//! `Imbued` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Imbued.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEntered
// Other overrides: ShouldStartAtBottomOfDrawPile, ShowAmount, CanEnchantCardType
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Imbued : EnchantmentModel
// {
//     public override bool ShouldStartAtBottomOfDrawPile => true;
//     public override bool ShowAmount => false;
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Skill;
//     }
//     public override async Task AfterAutoPrePlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Card.Owner && player.PlayerCombatState.TurnNumber <= 1)
//         {
//             await CardCmd.AutoPlay(choiceContext, Card, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Imbued;

impl Hooks<CardUid> for Imbued {}

impl EnchantmentBehavior for Imbued {
    fn ported(&self) -> bool {
        false
    }
}
