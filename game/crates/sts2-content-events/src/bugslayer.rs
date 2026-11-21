// PORT-STATUS: done
//! `Bugslayer` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Bugslayer.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class Bugslayer : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("Card1", ModelDb.Card<Exterminate>().Title),
//         new StringVar("Card2", ModelDb.Card<Squash>().Title)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Extermination, "BUGSLAYER.pages.INITIAL.options.EXTERMINATION", HoverTipFactory.FromCardWithCardHoverTips<Exterminate>()),
//             new EventOption(this, Squash, "BUGSLAYER.pages.INITIAL.options.SQUASH", HoverTipFactory.FromCardWithCardHoverTips<Squash>())
//         });
//     }
//     private async Task Extermination()
//     {
//         await AddAndPreview<Exterminate>(L10NLookup("BUGSLAYER.pages.EXTERMINATION.description"));
//     }
//     private async Task Squash()
//     {
//         await AddAndPreview<Squash>(L10NLookup("BUGSLAYER.pages.SQUASH.description"));
//     }
//     private async Task AddAndPreview<T>(LocString loc) where T : CardModel
//     {
//         CardModel card = Owner.RunState.CreateCard<T>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//         SetEventFinished(loc);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bugslayer;

/// `AddAndPreview<T>(loc)`
fn add_and_preview(cx: &mut Cx, id: CardId, page: &str) -> R {
    let me = event::owner(cx.g);
    let card = run::create_card(cx.g, me, id);
    CardPileCmd::add_to(cx, card, PileType::Deck)?;
    event::finish(cx, page)
}

impl EventBehavior for Bugslayer {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Card1", CardId::Exterminate.title());
        event::set_str_var(cx.g, "Card2", CardId::Squash.title());
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("BUGSLAYER.pages.INITIAL.options.EXTERMINATION"),
            EventOption::new("BUGSLAYER.pages.INITIAL.options.SQUASH"),
        ];
        match event::choose_option(cx, me, "BUGSLAYER.pages.INITIAL.description", &options)? {
            0 => add_and_preview(cx, CardId::Exterminate, "BUGSLAYER.pages.EXTERMINATION.description"),
            _ => add_and_preview(cx, CardId::Squash, "BUGSLAYER.pages.SQUASH.description"),
        }
    }
}
