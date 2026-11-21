// PORT-STATUS: done
//! `BurningSticks` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BurningSticks.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterCardExhausted, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BurningSticks : RelicModel
// {
//     private bool _wasUsedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     private bool WasUsedThisCombat
//     {
//         get
//         {
//             return _wasUsedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _wasUsedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         WasUsedThisCombat = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card.Owner == Owner && !WasUsedThisCombat && card.Type == CardType.Skill)
//         {
//             Flash();
//             CardModel card2 = card.CreateClone();
//             await CardPileCmd.AddGeneratedCardToCombat(card2, PileType.Hand, Owner);
//             Status = RelicStatus.Normal;
//             WasUsedThisCombat = true;
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         WasUsedThisCombat = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BurningSticks;

/// `_wasUsedThisCombat`
const WAS_USED_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for BurningSticks {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if !room.is_combat {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[WAS_USED_THIS_COMBAT] = 0;
        Ok(())
    }
    fn after_card_exhausted(&self, cx: &mut Cx, me: RelicRef, card: CardUid, _caused_by_ethereal: bool) -> R {
        // MP: `if (card.Owner == Owner && ...)`
        if cx.card(card).owner == cx.owner(me) && cx.relic(me).unwrap().state[WAS_USED_THIS_COMBAT] == 0 && cx.card(card).ty() == CardType::Skill {
            let card2 = card::create_clone(cx.g, card);
            CardPileCmd::add_generated_card_to_combat(cx, card2, PileType::Hand, true, CardPilePosition::Bottom)?;
            cx.relic_mut(me).unwrap().state[WAS_USED_THIS_COMBAT] = 1;
        }
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[WAS_USED_THIS_COMBAT] = 0;
        Ok(())
    }
}}

impl RelicBehavior for BurningSticks {}
