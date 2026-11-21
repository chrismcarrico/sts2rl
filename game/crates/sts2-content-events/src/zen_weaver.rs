// PORT-STATUS: done
//! `ZenWeaver` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/ZenWeaver.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class ZenWeaver : EventModel
// {
//     private const string _breathingTechniquesCostKey = "BreathingTechniquesCost";
//     private const string _emotionalAwarenessCostKey = "EmotionalAwarenessCost";
//     private const string _arachnidAcupunctureCostKey = "ArachnidAcupunctureCost";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DynamicVar("BreathingTechniquesCost", 50m),
//         new DynamicVar("EmotionalAwarenessCost", 125m),
//         new DynamicVar("ArachnidAcupunctureCost", 250m)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => (decimal)p.Gold >= DynamicVars["EmotionalAwarenessCost"].BaseValue);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         int gold = Owner.Gold;
//         EventOption eventOption = new EventOption(this, BreathingTechniques, "ZEN_WEAVER.pages.INITIAL.options.BREATHING_TECHNIQUES", HoverTipFactory.FromCardWithCardHoverTips<Enlightenment>());
//         EventOption eventOption2 = ((gold < DynamicVars["EmotionalAwarenessCost"].IntValue) ? CreateLockedOption() : new EventOption(this, EmotionalAwareness, "ZEN_WEAVER.pages.INITIAL.options.EMOTIONAL_AWARENESS"));
//         EventOption eventOption3 = ((gold < DynamicVars["ArachnidAcupunctureCost"].IntValue) ? CreateLockedOption() : new EventOption(this, ArachnidAcupuncture, "ZEN_WEAVER.pages.INITIAL.options.ARACHNID_ACUPUNCTURE"));
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3] { eventOption, eventOption2, eventOption3 });
//     }
//     private async Task BreathingTechniques()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["BreathingTechniquesCost"].IntValue, Owner, GoldLossType.Spent);
//         CardModel[] array = new CardModel[2];
//         for (int i = 0; i < array.Length; i++)
//         {
//             array[i] = Owner.RunState.CreateCard<Enlightenment>(Owner);
//         }
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(array, PileType.Deck));
//         SetEventFinished(L10NLookup("ZEN_WEAVER.pages.BREATHING_TECHNIQUES.description"));
//     }
//     private async Task EmotionalAwareness()
//     {
//         await RemoveCardsAndProceed(DynamicVars["EmotionalAwarenessCost"].IntValue, 1);
//         SetEventFinished(L10NLookup("ZEN_WEAVER.pages.EMOTIONAL_AWARENESS.description"));
//     }
//     private async Task ArachnidAcupuncture()
//     {
//         await RemoveCardsAndProceed(DynamicVars["ArachnidAcupunctureCost"].IntValue, 2);
//         SetEventFinished(L10NLookup("ZEN_WEAVER.pages.ARACHNID_ACUPUNCTURE.description"));
//     }
//     private async Task RemoveCardsAndProceed(int cost, int count)
//     {
//         await CardPileCmd.RemoveFromDeck((await CardSelectCmd.FromDeckForRemoval(Owner, new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, count))).ToList());
//         await PlayerCmd.LoseGold(cost, Owner, GoldLossType.Spent);
//     }
//     private EventOption CreateLockedOption()
//     {
//         return new EventOption(this, null, "ZEN_WEAVER.pages.INITIAL.options.LOCKED");
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ZenWeaver;

/// `RemoveCardsAndProceed(cost, count)`
fn remove_cards_and_proceed(cx: &mut Cx, cost: i32, count: i32) -> R {
    let me = event::owner(cx.g);
    let cards = CardSelectCmd::from_deck_for_removal(cx, me, Prefs::remove(count), None)?;
    CardPileCmd::remove_from_deck(cx, &cards)?;
    PlayerCmd::lose_gold(cx, me, Dec::from_i32(cost))
}

/// `CreateLockedOption()`
fn create_locked_option() -> EventOption {
    EventOption::locked("ZEN_WEAVER.pages.INITIAL.options.LOCKED")
}

impl EventBehavior for ZenWeaver {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "BreathingTechniquesCost", dec!(50));
        event::set_var(cx.g, "EmotionalAwarenessCost", dec!(125));
        event::set_var(cx.g, "ArachnidAcupunctureCost", dec!(250));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // `DynamicVars["EmotionalAwarenessCost"]` of the canonical event: 125.
        // MP: `runState.Players.All(p => p.Gold >= EmotionalAwarenessCost)`
        g.player_ids().all(|p| g.player(p).gold >= 125)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let gold = cx.player(me).gold;
        let event_option = EventOption::new("ZEN_WEAVER.pages.INITIAL.options.BREATHING_TECHNIQUES");
        let event_option2 = if gold < event::var_int(cx.g, "EmotionalAwarenessCost") {
            create_locked_option()
        } else {
            EventOption::new("ZEN_WEAVER.pages.INITIAL.options.EMOTIONAL_AWARENESS")
        };
        let event_option3 = if gold < event::var_int(cx.g, "ArachnidAcupunctureCost") {
            create_locked_option()
        } else {
            EventOption::new("ZEN_WEAVER.pages.INITIAL.options.ARACHNID_ACUPUNCTURE")
        };
        let options = [event_option, event_option2, event_option3];
        match event::choose_option(cx, me, "ZEN_WEAVER.pages.INITIAL.description", &options)? {
            0 => {
                // BreathingTechniques
                let cost = event::var_int(cx.g, "BreathingTechniquesCost");
                PlayerCmd::lose_gold(cx, me, Dec::from_i32(cost))?;
                let mut array = Vec::new();
                for _ in 0..2 {
                    array.push(run::create_card(cx.g, me, CardId::Enlightenment));
                }
                CardPileCmd::add_many(cx, &array, PileType::Deck, CardPilePosition::Bottom, None)?;
                event::finish(cx, "ZEN_WEAVER.pages.BREATHING_TECHNIQUES.description")
            }
            1 => {
                // EmotionalAwareness
                let cost = event::var_int(cx.g, "EmotionalAwarenessCost");
                remove_cards_and_proceed(cx, cost, 1)?;
                event::finish(cx, "ZEN_WEAVER.pages.EMOTIONAL_AWARENESS.description")
            }
            _ => {
                // ArachnidAcupuncture
                let cost = event::var_int(cx.g, "ArachnidAcupunctureCost");
                remove_cards_and_proceed(cx, cost, 2)?;
                event::finish(cx, "ZEN_WEAVER.pages.ARACHNID_ACUPUNCTURE.description")
            }
        }
    }
}
