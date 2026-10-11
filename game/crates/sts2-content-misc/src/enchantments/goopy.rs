// PORT-STATUS: done
//! `Goopy` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Goopy.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: HasExtraCardText, CanEnchant, OnEnchant, EnchantBlockAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Goopy : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override bool CanEnchant(CardModel card)
//     {
//         if (base.CanEnchant(card))
//         {
//             return card.Tags.Contains(CardTag.Defend);
//         }
//         return false;
//     }
//     protected override void OnEnchant()
//     {
//         Card.AddKeyword(CardKeyword.Exhaust);
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card != Card)
//         {
//             return Task.CompletedTask;
//         }
//         Amount++;
//         if (Card.DeckVersion != null)
//         {
//             Card.DeckVersion.Enchantment.Amount++;
//         }
//         return Task.CompletedTask;
//     }
//     public override decimal EnchantBlockAdditive(decimal originalBlock)
//     {
//         return Amount - 1;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Goopy;

hooks! { impl Hooks<CardUid> for Goopy {
    fn after_card_played(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        if play.card != me {
            return Ok(());
        }
        enchantment_mut(cx.g, me).amount += 1;
        if let Some(deck_version) = cx.card(me).deck_version {
            // `Card.DeckVersion.Enchantment.Amount++`: throws in C# if the deck card is not enchanted.
            enchantment_mut(cx.g, deck_version).amount += 1;
        }
        Ok(())
    }
}}

impl EnchantmentBehavior for Goopy {
    fn can_enchant(&self, g: &Game, card: CardUid) -> bool {
        g.card(card).tags().contains(Tags::DEFEND)
    }

    fn on_enchant(&self, g: &mut Game, card: CardUid) {
        g.card_mut(card).add_keyword(Keywords::EXHAUST);
    }

    fn enchant_block_additive(&self, g: &Game, card: CardUid, _original: Dec) -> Dec {
        Dec::from_i32(enchantment(g, card).amount - 1)
    }
}
