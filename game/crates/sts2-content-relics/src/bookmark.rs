// PORT-STATUS: stub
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

impl Hooks<RelicRef> for Bookmark {}

impl RelicBehavior for Bookmark {
    fn ported(&self) -> bool {
        false
    }
}
