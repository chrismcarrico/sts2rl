// PORT-STATUS: done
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

// DROPPED: `_cardsToSkip`. The copy is added with `clonedBy: this`, so the nested hook call stops at
// `clonedBy == null` before `CardsToSkip.Remove(card)` is evaluated; the set is written but never
// affects behaviour.

hooks! { impl Hooks<RelicRef> for BingBong {
    fn after_card_changed_piles(&self, cx: &mut Cx, me: RelicRef, card: CardUid, _old_pile: PileType, cloned_by: Option<ModelRef>) -> R {
        // MP: `card.Owner == Owner`
        if cx.card(card).pile == PileType::Deck && cx.card(card).owner == cx.owner(me) && cloned_by.is_none() {
            let copy = run::clone_card(cx.g, card);
            CardPileCmd::add(cx, copy, PileType::Deck, CardPilePosition::Bottom, Some(ModelRef::Relic(me)))?;
        }
        Ok(())
    }
}}

impl RelicBehavior for BingBong {}
