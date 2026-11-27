// PORT-STATUS: done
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

hooks! { impl Hooks<CardUid> for SlumberingEssence {
    fn before_flush(&self, cx: &mut Cx, me: CardUid, player: PlayerId) -> R {
        // MP: `if (player != Card.Owner) return;`
        if player != cx.card(me).owner {
            return Ok(());
        }
        if cx.card(me).pile != PileType::Hand {
            return Ok(());
        }
        cx.card_mut(me).cost.add_until_played(-1, false);
        Ok(())
    }
}}

impl EnchantmentBehavior for SlumberingEssence {}
