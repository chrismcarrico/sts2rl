// PORT-STATUS: done
//! `ThrowingAxe` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ThrowingAxe.cs`
//
// Hooks overridden in C#: AfterRoomEntered, ModifyCardPlayCount, AfterModifyingCardPlayCount, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ThrowingAxe : RelicModel
// {
//     private bool _usedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     private bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisCombat = value;
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         UsedThisCombat = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (UsedThisCombat)
//         {
//             return playCount;
//         }
//         if (card.Owner != Owner)
//         {
//             return playCount;
//         }
//         return playCount + 1;
//     }
//     public override Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         UsedThisCombat = true;
//         Flash();
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisCombat = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThrowingAxe;

/// `_usedThisCombat`
const USED_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for ThrowingAxe {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if !room.is_combat {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 0;
        Ok(())
    }
    fn modify_card_play_count(&self, g: &Game, me: RelicRef, card: CardUid, _target: Option<CreatureId>, play_count: i32) -> i32 {
        if g.relic(me).unwrap().state[USED_THIS_COMBAT] != 0 {
            return play_count;
        }
        // MP: `if (card.Owner != Owner) return playCount;`
        if g.card(card).owner != g.owner(me) {
            return play_count;
        }
        play_count + 1
    }
    fn after_modifying_card_play_count(&self, cx: &mut Cx, me: RelicRef, _card: CardUid) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 1;
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 0;
        Ok(())
    }
}}

impl RelicBehavior for ThrowingAxe {}
