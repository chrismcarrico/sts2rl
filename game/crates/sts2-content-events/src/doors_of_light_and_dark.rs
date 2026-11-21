// PORT-STATUS: done
//! `DoorsOfLightAndDark` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/DoorsOfLightAndDark.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class DoorsOfLightAndDark : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Light, "DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.options.LIGHT"),
//             new EventOption(this, Dark, "DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.options.DARK")
//         });
//     }
//     private Task Light()
//     {
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c?.IsUpgradable ?? false).ToList().StableShuffle(Rng)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item);
//         }
//         SetEventFinished(L10NLookup("DOORS_OF_LIGHT_AND_DARK.pages.LIGHT.description"));
//         return Task.CompletedTask;
//     }
//     private async Task Dark()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, 1), player: Owner)).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//         SetEventFinished(L10NLookup("DOORS_OF_LIGHT_AND_DARK.pages.DARK.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_a::upgrade_random_deck_cards;

pub struct DoorsOfLightAndDark;

impl EventBehavior for DoorsOfLightAndDark {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Cards", dec!(2));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.options.LIGHT"),
            EventOption::new("DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.options.DARK"),
        ];
        match event::choose_option(cx, me, "DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.description", &options)? {
            0 => {
                // Light
                let cards = event::var_int(cx.g, "Cards");
                upgrade_random_deck_cards(cx, cards as usize);
                event::finish(cx, "DOORS_OF_LIGHT_AND_DARK.pages.LIGHT.description")
            }
            _ => {
                // Dark
                let cards = CardSelectCmd::from_deck_for_removal(cx, me, Prefs::remove(1), None)?;
                CardPileCmd::remove_from_deck(cx, &cards)?;
                event::finish(cx, "DOORS_OF_LIGHT_AND_DARK.pages.DARK.description")
            }
        }
    }
}
