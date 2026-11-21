// PORT-STATUS: done
//! `WarHistorianRepy` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/WarHistorianRepy.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class WarHistorianRepy : EventModel
// {
//     public override bool IsShared => true;
//     private bool ShouldGetSecondReward
//     {
//         get
//         {
//             if (Owner.Deck.Cards.Any((CardModel c) => c is LanternKey))
//             {
//                 return Owner.RunState.Players.Count <= 1;
//             }
//             return false;
//         }
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, InitialUnlockCage, "WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CAGE", HoverTipFactory.FromRelic<HistoryCourse>().Concat(HoverTipFactory.FromCardWithCardHoverTips<LanternKey>())),
//             new EventOption(this, InitialUnlockChest, "WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CHEST", HoverTipFactory.FromCardWithCardHoverTips<LanternKey>())
//         });
//     }
//     private async Task InitialUnlockCage()
//     {
//         await RemoveLanternKeysForInitialChoice();
//         await UnlockCage();
//         if (ShouldGetSecondReward)
//         {
//             SetEventState(L10NLookup("WAR_HISTORIAN_REPY.pages.UNLOCK_CAGE.description"), new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, SecondUnlockChest, "WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CHEST", HoverTipFactory.FromCardWithCardHoverTips<LanternKey>())));
//         }
//         else
//         {
//             SetEventFinished(L10NLookup("WAR_HISTORIAN_REPY.pages.UNLOCK_CAGE.description"));
//         }
//     }
//     private async Task InitialUnlockChest()
//     {
//         await RemoveLanternKeysForInitialChoice();
//         await UnlockChest();
//         if (ShouldGetSecondReward)
//         {
//             SetEventState(L10NLookup("WAR_HISTORIAN_REPY.pages.UNLOCK_CHEST.description"), new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, SecondUnlockCage, "WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CAGE", HoverTipFactory.FromRelic<HistoryCourse>().Concat(HoverTipFactory.FromCardWithCardHoverTips<LanternKey>()))));
//         }
//         else
//         {
//             SetEventFinished(L10NLookup("WAR_HISTORIAN_REPY.pages.UNLOCK_CHEST.description"));
//         }
//     }
//     private async Task SecondUnlockCage()
//     {
//         SetEventFinished(L10NLookup("WAR_HISTORIAN_REPY.pages.EXTRA_UNLOCK_CAGE.description"));
//         await RemoveLanternKeysForSecondChoice();
//         await UnlockCage();
//     }
//     private async Task SecondUnlockChest()
//     {
//         SetEventFinished(L10NLookup("WAR_HISTORIAN_REPY.pages.EXTRA_UNLOCK_CHEST.description"));
//         await RemoveLanternKeysForSecondChoice();
//         await UnlockChest();
//     }
//     private async Task UnlockChest()
//     {
//         List<Reward> list = new List<Reward>();
//         list.Add(new PotionReward(Owner));
//         list.Add(new PotionReward(Owner));
//         list.Add(new RelicReward(Owner));
//         list.Add(new RelicReward(Owner));
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
//     private async Task UnlockCage()
//     {
//         Owner.RunState.ExtraFields.FreedRepy = true;
//         await RelicCmd.Obtain<HistoryCourse>(Owner);
//     }
//     private async Task RemoveLanternKeysForInitialChoice()
//     {
//         if (Owner.RunState.Players.Count > 1)
//         {
//             await RemoveLanternKeysForSecondChoice();
//         }
//         else
//         {
//             await RemoveFirstLanternKey();
//         }
//     }
//     private async Task RemoveFirstLanternKey()
//     {
//         CardModel cardModel = Owner.Deck.Cards.FirstOrDefault((CardModel c) => c is LanternKey);
//         if (cardModel != null)
//         {
//             PlayerCmd.CompleteQuest(cardModel);
//             await CardPileCmd.RemoveFromDeck(cardModel);
//         }
//     }
//     private async Task RemoveLanternKeysForSecondChoice()
//     {
//         List<CardModel> list = Owner.Deck.Cards.Where((CardModel c) => c is LanternKey).ToList();
//         foreach (CardModel item in list)
//         {
//             PlayerCmd.CompleteQuest(item);
//             await CardPileCmd.RemoveFromDeck(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WarHistorianRepy;

// DROPPED: `Owner.RunState.ExtraFields.FreedRepy = true` (read only by `NQueenRepyBgVfx`),
// `PlayerCmd.CompleteQuest(card)` (records the quest in the map-point history shown on the run summary).

/// `ShouldGetSecondReward`
fn should_get_second_reward(g: &Game, p: PlayerId) -> bool {
    if g.player(p).deck.iter().any(|c| g.card(*c).id == CardId::LanternKey) {
        // MP: `return Owner.RunState.Players.Count <= 1;`
        return g.players.len() <= 1;
    }
    false
}

/// `RemoveLanternKeysForInitialChoice()`
fn remove_lantern_keys_for_initial_choice(cx: &mut Cx) -> R {
    // MP: `if (Owner.RunState.Players.Count > 1) RemoveLanternKeysForSecondChoice(); else RemoveFirstLanternKey();`
    if cx.players.len() > 1 {
        remove_lantern_keys_for_second_choice(cx)
    } else {
        remove_first_lantern_key(cx)
    }
}

/// `UnlockChest()`
fn unlock_chest(cx: &mut Cx) -> R {
    let me = event::owner(cx.g);
    let list = vec![Reward::random_potion(), Reward::random_potion(), Reward::random_relic(), Reward::random_relic()];
    rewards::offer_custom(cx, me, list)
}

/// `UnlockCage()`
fn unlock_cage(cx: &mut Cx) -> R {
    let me = event::owner(cx.g);
    RelicCmd::obtain(cx, me, RelicId::HistoryCourse)?;
    Ok(())
}

/// `RemoveFirstLanternKey()`
fn remove_first_lantern_key(cx: &mut Cx) -> R {
    let me = event::owner(cx.g);
    let card_model = cx.player(me).deck.iter().copied().find(|c| cx.card(*c).id == CardId::LanternKey);
    if let Some(c) = card_model {
        CardPileCmd::remove_from_deck(cx, &[c])?;
    }
    Ok(())
}

/// `RemoveLanternKeysForSecondChoice()`
fn remove_lantern_keys_for_second_choice(cx: &mut Cx) -> R {
    let me = event::owner(cx.g);
    let list: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).id == CardId::LanternKey).collect();
    for item in list {
        CardPileCmd::remove_from_deck(cx, &[item])?;
    }
    Ok(())
}

impl EventBehavior for WarHistorianRepy {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    fn is_allowed(&self, _g: &Game) -> bool {
        false
    }

    // MP: `IsShared => true`: one event for the party; its logic runs for the owner.
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options =
            [EventOption::new("WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CAGE"), EventOption::new("WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CHEST")];
        match event::choose_option(cx, me, "WAR_HISTORIAN_REPY.pages.INITIAL.description", &options)? {
            0 => {
                // InitialUnlockCage
                remove_lantern_keys_for_initial_choice(cx)?;
                unlock_cage(cx)?;
                if should_get_second_reward(cx.g, event::owner(cx.g)) {
                    let options = [EventOption::new("WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CHEST")];
                    event::choose_option(cx, me, "WAR_HISTORIAN_REPY.pages.UNLOCK_CAGE.description", &options)?;
                    // SecondUnlockChest
                    event::finish(cx, "WAR_HISTORIAN_REPY.pages.EXTRA_UNLOCK_CHEST.description")?;
                    remove_lantern_keys_for_second_choice(cx)?;
                    unlock_chest(cx)
                } else {
                    event::finish(cx, "WAR_HISTORIAN_REPY.pages.UNLOCK_CAGE.description")
                }
            }
            _ => {
                // InitialUnlockChest
                remove_lantern_keys_for_initial_choice(cx)?;
                unlock_chest(cx)?;
                if should_get_second_reward(cx.g, event::owner(cx.g)) {
                    let options = [EventOption::new("WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CAGE")];
                    event::choose_option(cx, me, "WAR_HISTORIAN_REPY.pages.UNLOCK_CHEST.description", &options)?;
                    // SecondUnlockCage
                    event::finish(cx, "WAR_HISTORIAN_REPY.pages.EXTRA_UNLOCK_CAGE.description")?;
                    remove_lantern_keys_for_second_choice(cx)?;
                    unlock_cage(cx)
                } else {
                    event::finish(cx, "WAR_HISTORIAN_REPY.pages.UNLOCK_CHEST.description")
                }
            }
        }
    }
}
