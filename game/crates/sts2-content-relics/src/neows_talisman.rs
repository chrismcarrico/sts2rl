// PORT-STATUS: stub
//! `NeowsTalisman` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NeowsTalisman.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NeowsTalisman : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     public override Task AfterObtained()
//     {
//         List<CardModel> source = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.Rarity == CardRarity.Basic).ToList();
//         IEnumerable<CardModel> enumerable = new _003C_003Ez__ReadOnlyArray<CardModel>(new CardModel[2]
//         {
//             source.LastOrDefault((CardModel c) => c.Tags.Contains(CardTag.Strike)),
//             source.LastOrDefault((CardModel c) => c.Tags.Contains(CardTag.Defend))
//         });
//         foreach (CardModel item in enumerable)
//         {
//             if (item != null)
//             {
//                 CardCmd.Upgrade(item);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NeowsTalisman;

impl Hooks<RelicRef> for NeowsTalisman {}

impl RelicBehavior for NeowsTalisman {
    fn ported(&self) -> bool {
        false
    }
}
