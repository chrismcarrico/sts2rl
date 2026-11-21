// PORT-STATUS: done
//! `LostWisp` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/LostWisp.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class LostWisp : EventModel
// {
//     private const string _relicKey = "Relic";
//     private const string _curseKey = "Curse";
//     private const int _baseGold = 60;
//     private const int _goldVariance = 15;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new GoldVar(60),
//         new StringVar("Relic", ModelDb.Relic<MegaCrit.Sts2.Core.Models.Relics.LostWisp>().Title.GetFormattedText()),
//         new StringVar("Curse", ModelDb.Card<Decay>().Title)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         EventOption[] array = new EventOption[2];
//         Func<Task> onChosen = Claim;
//         List<IHoverTip> list = new List<IHoverTip>();
//         list.AddRange(HoverTipFactory.FromRelic<MegaCrit.Sts2.Core.Models.Relics.LostWisp>());
//         list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<Decay>());
//         array[0] = new EventOption(this, onChosen, "LOST_WISP.pages.INITIAL.options.CLAIM", list.ToArray());
//         array[1] = new EventOption(this, Search, "LOST_WISP.pages.INITIAL.options.SEARCH");
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(array);
//     }
//     public override void CalculateVars()
//     {
//         DynamicVars.Gold.BaseValue += (decimal)Rng.NextInt(-15, 16);
//     }
//     private async Task Claim()
//     {
//         await CardPileCmd.AddCursesToDeck(new _003C_003Ez__ReadOnlySingleElementList<CardModel>(ModelDb.Card<Decay>()), Owner);
//         await RelicCmd.Obtain<MegaCrit.Sts2.Core.Models.Relics.LostWisp>(Owner);
//         SetEventFinished(L10NLookup("LOST_WISP.pages.CLAIM.description"));
//     }
//     private async Task Search()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.IntValue, Owner);
//         SetEventFinished(L10NLookup("LOST_WISP.pages.SEARCH.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LostWisp;

/// `_baseGold`
const BASE_GOLD: i32 = 60;
/// `_goldVariance`
const GOLD_VARIANCE: i32 = 15;

impl EventBehavior for LostWisp {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Gold", Dec::from_i32(BASE_GOLD));
        event::set_str_var(cx.g, "Relic", RelicId::LostWisp.title());
        event::set_str_var(cx.g, "Curse", CardId::Decay.title());
        // CalculateVars
        let d = event::with_rng(cx, |r| r.next_int_range(-GOLD_VARIANCE, GOLD_VARIANCE + 1));
        event::set_var(cx.g, "Gold", Dec::from_i32(BASE_GOLD + d));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [EventOption::new("LOST_WISP.pages.INITIAL.options.CLAIM"), EventOption::new("LOST_WISP.pages.INITIAL.options.SEARCH")];
        match event::choose_option(cx, PlayerId::SOLO, "LOST_WISP.pages.INITIAL.description", &options)? {
            0 => {
                // Claim
                CardPileCmd::add_curses_to_deck(cx, PlayerId::SOLO, &[CardId::Decay])?;
                RelicCmd::obtain(cx, PlayerId::SOLO, RelicId::LostWisp)?;
                event::finish(cx, "LOST_WISP.pages.CLAIM.description")
            }
            _ => {
                // Search
                let gold = event::var_int(cx.g, "Gold");
                PlayerCmd::gain_gold(cx, PlayerId::SOLO, Dec::from_i32(gold))?;
                event::finish(cx, "LOST_WISP.pages.SEARCH.description")
            }
        }
    }
}
