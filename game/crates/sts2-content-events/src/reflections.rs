// PORT-STATUS: done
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

// DROPPED: `OnRoomEnter` (mirror VFX).

impl EventBehavior for Reflections {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [EventOption::new("REFLECTIONS.pages.INITIAL.options.TOUCH_A_MIRROR"), EventOption::new("REFLECTIONS.pages.INITIAL.options.SHATTER")];
        match event::choose_option(cx, me, "REFLECTIONS.pages.INITIAL.description", &options)? {
            0 => {
                // TouchAMirror
                let mut upgraded_cards: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgraded()).collect();
                for _ in 0..2 {
                    if upgraded_cards.is_empty() {
                        break;
                    }
                    let card_model = event::with_rng(cx, |r| r.next_item(&upgraded_cards)).expect("non-empty");
                    upgraded_cards.retain(|c| *c != card_model);
                    CardCmd::downgrade(cx.g, card_model);
                }
                let mut upgradable_cards: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
                for _ in 0..4 {
                    if upgradable_cards.is_empty() {
                        break;
                    }
                    let card_model2 = event::with_rng(cx, |r| r.next_item(&upgradable_cards)).expect("non-empty");
                    upgradable_cards.retain(|c| *c != card_model2);
                    CardCmd::upgrade(cx.g, card_model2);
                }
                event::finish(cx, "REFLECTIONS.pages.TOUCH_A_MIRROR.description")
            }
            _ => {
                // Shatter
                let original_deck_size = cx.player(me).deck.len();
                for i in 0..original_deck_size {
                    let original = cx.player(me).deck[i];
                    let card = run::clone_card(cx.g, original);
                    CardPileCmd::add_to(cx, card, PileType::Deck)?;
                }
                CardPileCmd::add_curse_to_deck(cx, me, CardId::BadLuck)?;
                event::finish(cx, "REFLECTIONS.pages.SHATTER.description")
            }
        }
    }
}
