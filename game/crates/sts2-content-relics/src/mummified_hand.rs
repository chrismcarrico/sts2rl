// PORT-STATUS: done
//! `MummifiedHand` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MummifiedHand.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MummifiedHand : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Power)
//         {
//             return Task.CompletedTask;
//         }
//         Rng combatCardSelection = Owner.RunState.Rng.CombatCardSelection;
//         IReadOnlyList<CardModel> cards = PileType.Hand.GetPile(Owner).Cards;
//         List<CardModel> list = cards.Where((CardModel c) => c.EnergyCost.GetWithModifiers(CostModifiers.None) > 0 || c.BaseStarCost > 0).ToList();
//         CardModel cardModel = combatCardSelection.NextItem(list.Where((CardModel c) => c.CostsEnergyOrStars(includeGlobalModifiers: true)));
//         if (cardModel == null)
//         {
//             cardModel = combatCardSelection.NextItem(cards.Where((CardModel c) => c.CostsEnergyOrStars(includeGlobalModifiers: true)));
//         }
//         if (cardModel == null)
//         {
//             cardModel = combatCardSelection.NextItem(list);
//         }
//         if (cardModel == null)
//         {
//             cardModel = combatCardSelection.NextItem(cards);
//         }
//         cardModel?.SetToFreeThisTurn();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MummifiedHand;

hooks! { impl Hooks<RelicRef> for MummifiedHand {
    fn after_card_played(&self, cx: &mut Cx, _me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(_me) {
            return Ok(());
        }
        if !hook::in_progress(cx.g) {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Power {
            return Ok(());
        }
        // `Rng combatCardSelection = Owner.RunState.Rng.CombatCardSelection;`
        let next_item = |cx: &mut Cx, items: &[CardUid]| cx.rng(Stream::CombatCardSelection).next_item(items);
        // MP: `PileType.Hand.GetPile(Owner)`
        let cards = cx.pc(cx.owner(_me)).hand.clone();
        let list: Vec<CardUid> =
            cards.iter().copied().filter(|&c| card::cost_with_modifiers(cx.g, c, false, false) > 0 || cx.card(c).base_star_cost > 0).collect();
        let first: Vec<CardUid> = list.iter().copied().filter(|&c| card::costs_energy_or_stars(cx.g, c, true)).collect();
        let mut card_model = next_item(cx, &first);
        if card_model.is_none() {
            let second: Vec<CardUid> = cards.iter().copied().filter(|&c| card::costs_energy_or_stars(cx.g, c, true)).collect();
            card_model = next_item(cx, &second);
        }
        if card_model.is_none() {
            card_model = next_item(cx, &list);
        }
        if card_model.is_none() {
            card_model = next_item(cx, &cards);
        }
        if let Some(c) = card_model {
            cx.card_mut(c).set_to_free_this_turn();
        }
        Ok(())
    }
}}

impl RelicBehavior for MummifiedHand {}
