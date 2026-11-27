// PORT-STATUS: done
//! `MawBank` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MawBank.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterItemPurchased
// Other overrides: Rarity, ShouldFlashOnPlayer, IsUsedUp
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MawBank : RelicModel
// {
//     private bool _hasItemBeenBought;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(12));
//     public override bool ShouldFlashOnPlayer => false;
//     public override bool IsUsedUp => HasItemBeenBought;
//     [SavedProperty]
//     public bool HasItemBeenBought
//     {
//         get
//         {
//             return _hasItemBeenBought;
//         }
//         set
//         {
//             AssertMutable();
//             _hasItemBeenBought = value;
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (Owner.RunState.BaseRoom == room && !HasItemBeenBought)
//         {
//             Flash();
//             await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         }
//     }
//     public override Task AfterItemPurchased(Player player, MerchantEntry itemPurchased, int goldSpent)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (HasItemBeenBought)
//         {
//             return Task.CompletedTask;
//         }
//         if (goldSpent <= 0)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         HasItemBeenBought = true;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MawBank;

/// `HasItemBeenBought` (`[SavedProperty]`)
pub const HAS_ITEM_BEEN_BOUGHT: usize = 0;

hooks! { impl Hooks<RelicRef> for MawBank {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        // `Owner.RunState.BaseRoom == room`: the map point's own room, not a combat started inside an
        // event (whose room type differs from the base room's).
        let is_base_room = !cx.in_run() || cx.run().room_type == room.room_type;
        if is_base_room && cx.relic(me).expect("relic").state[HAS_ITEM_BEEN_BOUGHT] == 0 {
            PlayerCmd::gain_gold(cx, cx.owner(me), cx.relic_var(RelicId::MawBank, Var::Gold))?;
        }
        Ok(())
    }
    fn after_item_purchased(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, _entry: &ShopEntryInfo, gold_spent: i32) -> R {
        // MP: `if (player != Owner) return;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.relic(me).expect("relic").state[HAS_ITEM_BEEN_BOUGHT] != 0 {
            return Ok(());
        }
        if gold_spent <= 0 {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[HAS_ITEM_BEEN_BOUGHT] = 1;
        Ok(())
    }
}}

impl RelicBehavior for MawBank {
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        g.relic(me).is_some_and(|r| r.state[HAS_ITEM_BEEN_BOUGHT] != 0)
    }
}
