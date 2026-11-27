// PORT-STATUS: done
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
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner` is the relic holder, not the first player
        let source: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).rarity() == CardRarity::Basic).collect();
        let enumerable = [
            source.iter().copied().rfind(|c| cx.card(*c).tags().contains(Tags::STRIKE)),
            source.iter().copied().rfind(|c| cx.card(*c).tags().contains(Tags::DEFEND)),
        ];
        for item in enumerable.into_iter().flatten() {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
