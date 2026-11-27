// PORT-STATUS: done
//! `Bookmark` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Bookmark.cs`
//
// Hooks overridden in C#: AfterFlush
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Bookmark : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     public override Task AfterFlush(PlayerChoiceContext choiceContext, Player player, IReadOnlyCollection<CardModel> flushedCards, IReadOnlyCollection<CardModel> retainedCards)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         List<CardModel> list = retainedCards.Where((CardModel c) => !c.EnergyCost.CostsX && c.EnergyCost.GetWithModifiers(CostModifiers.Local) > 0).ToList();
//         if (list.Count == 0)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         Owner.RunState.Rng.CombatCardSelection.NextItem(list)?.EnergyCost.AddUntilPlayed(-1);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bookmark;

hooks! { impl Hooks<RelicRef> for Bookmark {
    fn after_flush(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, _flushed: &[CardUid], retained: &[CardUid]) -> R {
        // MP: `if (player != Owner) return;`
        if player != cx.owner(me) {
            return Ok(());
        }
        // `GetWithModifiers(CostModifiers.Local)`
        let list: Vec<CardUid> =
            retained.iter().copied().filter(|&c| !cx.card(c).cost.costs_x && card::cost_with_modifiers(cx.g, c, true, false) > 0).collect();
        if list.is_empty() {
            return Ok(());
        }
        if let Some(c) = cx.rng(Stream::CombatCardSelection).next_item(&list) {
            cx.card_mut(c).cost.add_until_played(-1, false);
        }
        Ok(())
    }
}}

impl RelicBehavior for Bookmark {}
