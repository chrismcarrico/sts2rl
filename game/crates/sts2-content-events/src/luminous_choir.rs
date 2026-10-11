// PORT-STATUS: blocked
//! `LuminousChoir` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/LuminousChoir.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class LuminousChoir : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(149));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => (decimal)p.Gold >= DynamicVars.Gold.BaseValue && p.RelicGrabBag.HasAvailableRelics(runState));
//     }
//     public override void CalculateVars()
//     {
//         DynamicVars.Gold.BaseValue -= (decimal)Rng.NextInt(0, 50);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         int num = 1;
//         List<EventOption> list = new List<EventOption>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//         int index = 0;
//         span[index] = new EventOption(this, ReachIntoTheFlesh, "LUMINOUS_CHOIR.pages.INITIAL.options.REACH_INTO_THE_FLESH", HoverTipFactory.FromCardWithCardHoverTips<SporeMind>());
//         List<EventOption> list2 = list;
//         if (Owner.Gold >= DynamicVars.Gold.IntValue)
//         {
//             list2.Add(new EventOption(this, OfferTribute, "LUMINOUS_CHOIR.pages.INITIAL.options.OFFER_TRIBUTE"));
//         }
//         else
//         {
//             list2.Add(new EventOption(this, null, "LUMINOUS_CHOIR.pages.INITIAL.options.OFFER_TRIBUTE_LOCKED"));
//         }
//         return list2;
//     }
//     private async Task ReachIntoTheFlesh()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, 2), player: Owner)).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//         await CardPileCmd.AddCurseToDeck<SporeMind>(Owner);
//         SetEventFinished(L10NLookup("LUMINOUS_CHOIR.pages.REACH_INTO_THE_FLESH.description"));
//     }
//     private async Task OfferTribute()
//     {
//         await PlayerCmd.LoseGold(DynamicVars.Gold.IntValue, Owner, GoldLossType.Spent);
//         RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//         await RelicCmd.Obtain(relic, Owner);
//         SetEventFinished(L10NLookup("LUMINOUS_CHOIR.pages.OFFER_TRIBUTE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_a::has_available_relics;

pub struct LuminousChoir;

/// `CanonicalVars`: `GoldVar(149)`
const BASE_GOLD: i32 = 149;

impl EventBehavior for LuminousChoir {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Gold", Dec::from_i32(BASE_GOLD));
        // CalculateVars
        let d = event::with_rng(cx, |r| r.next_int_range(0, 50));
        event::set_var(cx.g, "Gold", Dec::from_i32(BASE_GOLD - d));
        Ok(())
    }

    fn ported(&self) -> bool {
        false
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // Evaluated on the canonical event, whose `Gold` var is still the base value.
        // BLOCKED(core): relic-grab-bag-has-available-relics
        // `RelicGrabBag.HasAvailableRelics(runState)` is not in the engine; a read-only copy lives in
        // `helpers_events_a::has_available_relics` until it is, so the condition is live.
        g.player.gold >= BASE_GOLD && has_available_relics(g)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let mut options = vec![EventOption::new("LUMINOUS_CHOIR.pages.INITIAL.options.REACH_INTO_THE_FLESH")];
        if cx.player.gold >= event::var_int(cx.g, "Gold") {
            options.push(EventOption::new("LUMINOUS_CHOIR.pages.INITIAL.options.OFFER_TRIBUTE"));
        } else {
            options.push(EventOption::locked("LUMINOUS_CHOIR.pages.INITIAL.options.OFFER_TRIBUTE_LOCKED"));
        }
        match event::choose_option(cx, "LUMINOUS_CHOIR.pages.INITIAL.description", &options)? {
            0 => {
                // ReachIntoTheFlesh
                let cards = CardSelectCmd::from_deck_for_removal(cx, Prefs::remove(2), None)?;
                CardPileCmd::remove_from_deck(cx, &cards)?;
                CardPileCmd::add_curse_to_deck(cx, CardId::SporeMind)?;
                event::finish(cx, "LUMINOUS_CHOIR.pages.REACH_INTO_THE_FLESH.description")
            }
            _ => {
                // OfferTribute
                let gold = event::var_int(cx.g, "Gold");
                PlayerCmd::lose_gold(cx, Dec::from_i32(gold))?;
                let relic = relic_bag::pull_next_relic_from_front(cx.g);
                RelicCmd::obtain(cx, relic)?;
                event::finish(cx, "LUMINOUS_CHOIR.pages.OFFER_TRIBUTE.description")
            }
        }
    }
}
