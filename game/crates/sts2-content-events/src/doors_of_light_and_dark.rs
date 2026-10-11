// PORT-STATUS: stub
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

pub struct DoorsOfLightAndDark;

impl EventBehavior for DoorsOfLightAndDark {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
