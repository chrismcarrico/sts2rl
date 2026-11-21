// PORT-STATUS: done
//! `PrayerWheel` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PrayerWheel.cs`
//
// Hooks overridden in C#: TryModifyRewards
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PrayerWheel : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool TryModifyRewards(Player player, List<Reward> rewards, AbstractRoom? room)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (room == null || room.RoomType != RoomType.Monster)
//         {
//             return false;
//         }
//         rewards.Add(new CardReward(CardCreationOptions.ForRoom(player, RoomType.Monster), 3, player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PrayerWheel;

hooks! { impl Hooks<RelicRef> for PrayerWheel {
    fn try_modify_rewards(&self, cx: &mut Cx, _me: RelicRef, _player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool) -> R {
        if room.is_none_or(|r| r.room_type != RoomType::Monster) {
            return Ok(());
        }
        rewards.push(Reward::cards(CardCreationOptions::for_room(cx.g, cx.owner(_me), RoomType::Monster), 3));
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for PrayerWheel {}
