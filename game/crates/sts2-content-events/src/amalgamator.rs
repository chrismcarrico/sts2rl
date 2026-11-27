// PORT-STATUS: done
//! `Amalgamator` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Amalgamator.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class Amalgamator : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("Card1", ModelDb.Card<UltimateStrike>().Title),
//         new StringVar("Card2", ModelDb.Card<UltimateDefend>().Title)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Deck.Cards.Count((CardModel c) => IsValid(CardTag.Strike, c)) >= 2 && p.Deck.Cards.Count((CardModel c) => IsValid(CardTag.Defend, c)) >= 2);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, CombineStrikes, InitialOptionKey("COMBINE_STRIKES"), HoverTipFactory.FromCardWithCardHoverTips<UltimateStrike>()),
//             new EventOption(this, CombineDefends, InitialOptionKey("COMBINE_DEFENDS"), HoverTipFactory.FromCardWithCardHoverTips<UltimateDefend>())
//         });
//     }
//     private async Task CombineStrikes()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, 2), player: Owner, filter: (CardModel c) => IsValid(CardTag.Strike, c))).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//         NDebugAudioManager.Instance?.Play("card_smith.mp3", 1f, PitchVariance.Small);
//         NGame.Instance.ScreenShakeTrauma(ShakeStrength.Strong);
//         await Task.Delay(300);
//         NDebugAudioManager.Instance?.Play("card_smith.mp3", 1f, PitchVariance.Small);
//         NGame.Instance.ScreenShakeTrauma(ShakeStrength.Strong);
//         CardModel card = Owner.RunState.CreateCard<UltimateStrike>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//         SetEventFinished(L10NLookup("AMALGAMATOR.pages.COMBINE_STRIKES.description"));
//     }
//     private async Task CombineDefends()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, 2), player: Owner, filter: (CardModel c) => IsValid(CardTag.Defend, c))).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//         NDebugAudioManager.Instance?.Play("card_smith.mp3", 1f, PitchVariance.Small);
//         NGame.Instance.ScreenShakeTrauma(ShakeStrength.Strong);
//         await Task.Delay(300);
//         NDebugAudioManager.Instance?.Play("card_smith.mp3", 1f, PitchVariance.Small);
//         NGame.Instance.ScreenShakeTrauma(ShakeStrength.Strong);
//         CardModel card = Owner.RunState.CreateCard<UltimateDefend>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//         SetEventFinished(L10NLookup("AMALGAMATOR.pages.COMBINE_DEFENDS.description"));
//     }
//     private static bool IsValid(CardTag tag, CardModel card)
//     {
//         if (card.Tags.Contains(tag))
//         {
//             if (card != null && card.Rarity == CardRarity.Basic)
//             {
//                 return card.IsRemovable;
//             }
//             return false;
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Amalgamator;

/// `IsValid(tag, card)`
fn is_valid(g: &Game, tag: Tags, c: CardUid) -> bool {
    let ci = g.card(c);
    if ci.tags().contains(tag) {
        if ci.rarity() == CardRarity::Basic {
            return card::is_removable(g, c);
        }
        return false;
    }
    false
}

/// `CombineStrikes` / `CombineDefends`
fn combine(cx: &mut Cx, tag: Tags, result: CardId, page: &str) -> R {
    let me = event::owner(cx.g);
    let cards = CardSelectCmd::from_deck_for_removal(cx, me, Prefs::remove(2), Some(&|g: &Game, c: CardUid| is_valid(g, tag, c)))?;
    CardPileCmd::remove_from_deck(cx, &cards)?;
    let card = run::create_card(cx.g, me, result);
    CardPileCmd::add_to(cx, card, PileType::Deck)?;
    event::finish(cx, page)
}

impl EventBehavior for Amalgamator {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Card1", CardId::UltimateStrike.title());
        event::set_str_var(cx.g, "Card2", CardId::UltimateDefend.title());
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => ...)`
        g.player_ids().all(|p| {
            let deck = &g.player(p).deck;
            deck.iter().filter(|c| is_valid(g, Tags::STRIKE, **c)).count() >= 2 && deck.iter().filter(|c| is_valid(g, Tags::DEFEND, **c)).count() >= 2
        })
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new(event::option_key(EventId::Amalgamator, "INITIAL", "COMBINE_STRIKES")),
            EventOption::new(event::option_key(EventId::Amalgamator, "INITIAL", "COMBINE_DEFENDS")),
        ];
        match event::choose_option(cx, me, "AMALGAMATOR.pages.INITIAL.description", &options)? {
            0 => combine(cx, Tags::STRIKE, CardId::UltimateStrike, "AMALGAMATOR.pages.COMBINE_STRIKES.description"),
            _ => combine(cx, Tags::DEFEND, CardId::UltimateDefend, "AMALGAMATOR.pages.COMBINE_DEFENDS.description"),
        }
    }
}
