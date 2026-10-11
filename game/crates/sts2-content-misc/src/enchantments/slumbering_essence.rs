// PORT-STATUS: stub
//! `SlumberingEssence` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/SlumberingEssence.cs`
//
// Hooks overridden in C#: BeforeFlush
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class SlumberingEssence : EnchantmentModel
// {
//     public override Task BeforeFlush(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Card.Owner)
//         {
//             return Task.CompletedTask;
//         }
//         CardPile? pile = Card.Pile;
//         if (pile == null || pile.Type != PileType.Hand)
//         {
//             return Task.CompletedTask;
//         }
//         Card.EnergyCost.AddUntilPlayed(-1);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlumberingEssence;

impl Hooks<CardUid> for SlumberingEssence {}

impl EnchantmentBehavior for SlumberingEssence {
    fn ported(&self) -> bool {
        false
    }
}
