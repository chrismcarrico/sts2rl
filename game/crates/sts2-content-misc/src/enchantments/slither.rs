// PORT-STATUS: done
//! `Slither` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Slither.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: CanEnchant
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Slither : EnchantmentModel
// {
//     private int _testEnergyCostOverride = -1;
//     public int TestEnergyCostOverride
//     {
//         get
//         {
//             return _testEnergyCostOverride;
//         }
//         set
//         {
//             if (TestMode.IsOff)
//             {
//                 throw new InvalidOperationException("Only set this value in test mode.");
//             }
//             AssertMutable();
//             _testEnergyCostOverride = value;
//         }
//     }
//     public override bool CanEnchant(CardModel card)
//     {
//         if (base.CanEnchant(card) && !card.Keywords.Contains(CardKeyword.Unplayable))
//         {
//             return !card.EnergyCost.CostsX;
//         }
//         return false;
//     }
//     public override Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card != Card)
//         {
//             return Task.CompletedTask;
//         }
//         if (Card.Pile.Type != PileType.Hand)
//         {
//             return Task.CompletedTask;
//         }
//         Card.EnergyCost.SetThisCombat(NextEnergyCost());
//         NCard.FindOnTable(card)?.PlayRandomizeCostAnim();
//         return Task.CompletedTask;
//     }
//     private int NextEnergyCost()
//     {
//         if (TestEnergyCostOverride >= 0)
//         {
//             return TestEnergyCostOverride;
//         }
//         return Card.Owner.RunState.Rng.CombatEnergyCosts.NextInt(4);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Slither;

// DROPPED: TestEnergyCostOverride: only settable in test mode; `NextEnergyCost()` always takes the RNG branch.

hooks! { impl Hooks<CardUid> for Slither {
    fn after_card_drawn(&self, cx: &mut Cx, me: CardUid, card: CardUid, _from_hand_draw: bool) -> R {
        if card != me {
            return Ok(());
        }
        if cx.card(me).pile != PileType::Hand {
            return Ok(());
        }
        // NextEnergyCost()
        let cost = cx.rng(Stream::CombatEnergyCosts).next_int(4);
        cx.card_mut(me).cost.set_this_combat(cost, false);
        Ok(())
    }
}}

impl EnchantmentBehavior for Slither {
    fn can_enchant(&self, g: &Game, card: CardUid) -> bool {
        !card::has_keyword(g, card, Keywords::UNPLAYABLE) && !g.card(card).cost.costs_x
    }
}
