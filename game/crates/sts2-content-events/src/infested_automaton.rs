// PORT-STATUS: stub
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

pub struct InfestedAutomaton;

impl EventBehavior for InfestedAutomaton {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
