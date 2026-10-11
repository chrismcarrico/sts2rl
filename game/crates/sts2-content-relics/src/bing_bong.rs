// PORT-STATUS: stub
//! `BingBong` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BingBong.cs`
//
// Hooks overridden in C#: AfterCardChangedPiles
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BingBong : RelicModel
// {
//     private HashSet<CardModel>? _cardsToSkip;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     private HashSet<CardModel> CardsToSkip
//     {
//         get
//         {
//             AssertMutable();
//             if (_cardsToSkip == null)
//             {
//                 _cardsToSkip = new HashSet<CardModel>();
//             }
//             return _cardsToSkip;
//         }
//     }
//     public override async Task AfterCardChangedPiles(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         CardPile? pile = card.Pile;
//         if (pile != null && pile.Type == PileType.Deck && card.Owner == Owner && clonedBy == null && !CardsToSkip.Remove(card))
//         {
//             Flash();
//             CardModel cardModel = Owner.RunState.CloneCard(card);
//             CardsToSkip.Add(cardModel);
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(cardModel, PileType.Deck, CardPilePosition.Bottom, this));
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BingBong;

impl Hooks<RelicRef> for BingBong {}

impl RelicBehavior for BingBong {
    fn ported(&self) -> bool {
        false
    }
}
