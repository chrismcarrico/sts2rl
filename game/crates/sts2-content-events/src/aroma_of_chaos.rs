// PORT-STATUS: done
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
    fn run(&self, cx: &mut Cx) -> R {
        let options = [
            EventOption::new("AROMA_OF_CHAOS.pages.INITIAL.options.LET_GO"),
            EventOption::new("AROMA_OF_CHAOS.pages.INITIAL.options.MAINTAIN_CONTROL"),
        ];
        match event::choose_option(cx, "AROMA_OF_CHAOS.pages.INITIAL.description", &options)? {
            0 => {
                // LetGo
                let card_model = CardSelectCmd::from_deck_for_transformation(cx, Prefs::transform(1))?.first().copied();
                if let Some(c) = card_model {
                    // CardCmd.TransformToRandom(card, Rng): `new CardTransformation(original).GetReplacement(rng)`
                    // (not in combat), then `CardCmd.Transform`.
                    let replacement = run::with_rng(cx.g, RngSel::Event, |g, r| CardFactory::create_random_card_for_transform(g, c, false, r));
                    CardCmd::transform(cx, c, replacement)?;
                }
                event::finish(cx, "AROMA_OF_CHAOS.pages.LET_GO.description")
            }
            _ => {
                // MaintainControl
                let card_model = CardSelectCmd::from_deck_for_upgrade(cx, Prefs::upgrade(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::upgrade(cx.g, c);
                }
                // locString.Add("AromaPrinciple", new LocString("characters", "<CHARACTER>.aromaPrinciple"))
                let aroma_principle = format!("@characters:{}.aromaPrinciple", cx.player.character.slug());
                event::set_str_var(cx.g, "AromaPrinciple", aroma_principle);
                event::finish(cx, "AROMA_OF_CHAOS.pages.MAINTAIN_CONTROL.description")
            }
        }
    }
}
