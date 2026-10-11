// PORT-STATUS: stub
//! `GhostSeed` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GhostSeed.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GhostSeed : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (!CanAffect(card))
//         {
//             return Task.CompletedTask;
//         }
//         CardCmd.ApplyKeyword(card, CardKeyword.Ethereal);
//         return Task.CompletedTask;
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         IEnumerable<CardModel> allCards = Owner.PlayerCombatState.AllCards;
//         foreach (CardModel item in allCards)
//         {
//             if (CanAffect(item))
//             {
//                 CardCmd.ApplyKeyword(item, CardKeyword.Ethereal);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     private static bool CanAffect(CardModel card)
//     {
//         if (card.Rarity == CardRarity.Basic && (card.Tags.Contains(CardTag.Strike) || card.Tags.Contains(CardTag.Defend)))
//         {
//             return !card.GetKeywordsWithSources(KeywordSources.Local).Contains(CardKeyword.Ethereal);
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GhostSeed;

impl Hooks<RelicRef> for GhostSeed {}

impl RelicBehavior for GhostSeed {
    fn ported(&self) -> bool {
        false
    }
}
