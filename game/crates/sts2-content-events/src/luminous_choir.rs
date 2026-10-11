// PORT-STATUS: stub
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

pub struct LuminousChoir;

impl EventBehavior for LuminousChoir {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
