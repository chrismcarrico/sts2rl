// PORT-STATUS: done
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

/// `CanAffect(card)`
fn can_affect(g: &Game, card: CardUid) -> bool {
    let c = g.card(card);
    if c.rarity() == CardRarity::Basic && (c.tags().contains(Tags::STRIKE) || c.tags().contains(Tags::DEFEND)) {
        // `GetKeywordsWithSources(KeywordSources.Local)`
        return !c.keywords.contains(Keywords::ETHEREAL);
    }
    false
}

hooks! { impl Hooks<RelicRef> for GhostSeed {
    fn after_card_entered_combat(&self, cx: &mut Cx, _me: RelicRef, card: CardUid) -> R {
        if !can_affect(cx.g, card) {
            return Ok(());
        }
        CardCmd::apply_keyword(cx.g, card, Keywords::ETHEREAL);
        Ok(())
    }
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if !room.is_combat {
            return Ok(());
        }
        // `Owner.PlayerCombatState.AllCards`
        // MP: the owner's piles only.
        let owner = cx.owner(_me);
        let mut all_cards: Vec<CardUid> = Vec::new();
        for pile in ALL_PILES {
            all_cards.extend(cx.pc(owner).pile(pile).iter().copied());
        }
        for item in all_cards {
            if can_affect(cx.g, item) {
                CardCmd::apply_keyword(cx.g, item, Keywords::ETHEREAL);
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for GhostSeed {}
