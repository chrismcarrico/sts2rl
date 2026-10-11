// PORT-STATUS: stub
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

impl Hooks<RelicRef> for PrayerWheel {}

impl RelicBehavior for PrayerWheel {
    fn ported(&self) -> bool {
        false
    }
}
