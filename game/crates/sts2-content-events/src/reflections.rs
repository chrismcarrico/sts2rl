// PORT-STATUS: stub
//! `Reflections` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Reflections.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class Reflections : EventModel
// {
//     public override void OnRoomEnter()
//     {
//         NEventRoom.Instance?.VfxContainer?.AddChildSafely(NMirrorVfx.Create());
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, TouchAMirror, "REFLECTIONS.pages.INITIAL.options.TOUCH_A_MIRROR"),
//             new EventOption(this, Shatter, "REFLECTIONS.pages.INITIAL.options.SHATTER", HoverTipFactory.FromCardWithCardHoverTips<BadLuck>())
//         });
//     }
//     private async Task TouchAMirror()
//     {
//         List<CardModel> upgradedCards = Owner.Deck.Cards.Where((CardModel c) => c.IsUpgraded).ToList();
//         for (int i = 0; i < 2; i++)
//         {
//             if (upgradedCards.Count <= 0)
//             {
//                 break;
//             }
//             CardModel cardModel = Rng.NextItem(upgradedCards);
//             upgradedCards.Remove(cardModel);
//             CardCmd.Downgrade(cardModel);
//             CardCmd.Preview(cardModel, 1.2f, CardPreviewStyle.MessyLayout);
//             await Cmd.CustomScaledWait(0.3f, 0.5f);
//         }
//         List<CardModel> upgradableCards = Owner.Deck.Cards.Where((CardModel c) => c.IsUpgradable).ToList();
//         for (int i = 0; i < 4; i++)
//         {
//             if (upgradableCards.Count <= 0)
//             {
//                 break;
//             }
//             CardModel cardModel2 = Rng.NextItem(upgradableCards);
//             upgradableCards.Remove(cardModel2);
//             CardCmd.Upgrade(cardModel2, CardPreviewStyle.MessyLayout);
//             await Cmd.CustomScaledWait(0.3f, 0.5f);
//         }
//         await Cmd.CustomScaledWait(0.6f, 1.2f);
//         SetEventFinished(L10NLookup("REFLECTIONS.pages.TOUCH_A_MIRROR.description"));
//     }
//     private async Task Shatter()
//     {
//         int originalDeckSize = Owner.Deck.Cards.Count;
//         for (int i = 0; i < originalDeckSize; i++)
//         {
//             CardModel card = Owner.RunState.CloneCard(Owner.Deck.Cards[i]);
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 1.2f, CardPreviewStyle.MessyLayout);
//             await Cmd.CustomScaledWait(0.1f, 0.2f);
//         }
//         await Cmd.CustomScaledWait(0.6f, 1.2f);
//         await CardPileCmd.AddCurseToDeck<BadLuck>(Owner);
//         SetEventFinished(L10NLookup("REFLECTIONS.pages.SHATTER.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Reflections;

impl EventBehavior for Reflections {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
