// PORT-STATUS: done
//! `InfestedAutomaton` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/InfestedAutomaton.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class InfestedAutomaton : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => Array.Empty<DynamicVar>();
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Study, "INFESTED_AUTOMATON.pages.INITIAL.options.STUDY"),
//             new EventOption(this, TouchCore, "INFESTED_AUTOMATON.pages.INITIAL.options.TOUCH_CORE")
//         });
//     }
//     private async Task Study()
//     {
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithDefaultOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), (CardModel c) => c.Type == CardType.Power);
//         CardModel cardModel = CardFactory.CreateForReward(Owner, 1, options).FirstOrDefault()?.Card;
//         if (cardModel != null)
//         {
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(cardModel, PileType.Deck), 1.2f, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("INFESTED_AUTOMATON.pages.STUDY.description"));
//     }
//     private async Task TouchCore()
//     {
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithDefaultOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), (CardModel c) =>
//         {
//             CardEnergyCost energyCost = c.EnergyCost;
//             return energyCost != null && energyCost.Canonical == 0 && !energyCost.CostsX;
//         }).WithFlags(CardCreationFlags.NoCardPoolModifications);
//         CardModel cardModel = CardFactory.CreateForReward(Owner, 1, options).FirstOrDefault()?.Card;
//         if (cardModel != null)
//         {
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(cardModel, PileType.Deck), 1.2f, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("INFESTED_AUTOMATON.pages.TOUCH_CORE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_a::zero_cost_not_x_filter;

pub struct InfestedAutomaton;

/// The shared tail of `Study` / `TouchCore`: create one reward card and add it to the deck.
fn add_one(cx: &mut Cx, options: CardCreationOptions) -> R {
    let me = event::owner(cx.g);
    let card_model = rewards::create_for_reward(cx, me, 1, &options)?.first().copied();
    if let Some(c) = card_model {
        CardPileCmd::add_to(cx, c, PileType::Deck)?;
    }
    Ok(())
}

impl EventBehavior for InfestedAutomaton {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("INFESTED_AUTOMATON.pages.INITIAL.options.STUDY"),
            EventOption::new("INFESTED_AUTOMATON.pages.INITIAL.options.TOUCH_CORE"),
        ];
        let pool = cx.player(me).character.def().card_pool.expect("character has a card pool");
        match event::choose_option(cx, me, "INFESTED_AUTOMATON.pages.INITIAL.description", &options)? {
            0 => {
                // Study
                let options = CardCreationOptions::for_non_combat_with_default_odds(vec![pool], CardFilter::Type(CardType::Power));
                add_one(cx, options)?;
                event::finish(cx, "INFESTED_AUTOMATON.pages.STUDY.description")
            }
            _ => {
                // TouchCore
                let options = CardCreationOptions::for_non_combat_with_default_odds(vec![pool], zero_cost_not_x_filter())
                    .with_flags(CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
                add_one(cx, options)?;
                event::finish(cx, "INFESTED_AUTOMATON.pages.TOUCH_CORE.description")
            }
        }
    }
}
