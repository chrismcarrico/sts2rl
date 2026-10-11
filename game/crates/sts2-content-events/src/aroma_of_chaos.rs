// PORT-STATUS: stub
//! `AromaOfChaos` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/AromaOfChaos.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class AromaOfChaos : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => Array.Empty<DynamicVar>();
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, LetGo, "AROMA_OF_CHAOS.pages.INITIAL.options.LET_GO", HoverTipFactory.Static(StaticHoverTip.Transform)),
//             new EventOption(this, MaintainControl, "AROMA_OF_CHAOS.pages.INITIAL.options.MAINTAIN_CONTROL")
//         });
//     }
//     private async Task LetGo()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForTransformation(Owner, new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.TransformToRandom(cardModel, Rng, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("AROMA_OF_CHAOS.pages.LET_GO.description"));
//     }
//     private async Task MaintainControl()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForUpgrade(Owner, new CardSelectorPrefs(CardSelectorPrefs.UpgradeSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Upgrade(cardModel);
//         }
//         LocString locString = L10NLookup("AROMA_OF_CHAOS.pages.MAINTAIN_CONTROL.description");
//         locString.Add("AromaPrinciple", new LocString("characters", Owner.Character.Id.Entry + ".aromaPrinciple"));
//         SetEventFinished(locString);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AromaOfChaos;

impl EventBehavior for AromaOfChaos {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
