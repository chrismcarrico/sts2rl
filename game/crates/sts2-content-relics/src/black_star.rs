// PORT-STATUS: stub
//! `BlackStar` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BlackStar.cs`
//
// Hooks overridden in C#: TryModifyRewards
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BlackStar : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool TryModifyRewards(Player player, List<Reward> rewards, AbstractRoom? room)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (room == null || room.RoomType != RoomType.Elite)
//         {
//             return false;
//         }
//         rewards.Add(new RelicReward(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlackStar;

impl Hooks<RelicRef> for BlackStar {}

impl RelicBehavior for BlackStar {
    fn ported(&self) -> bool {
        false
    }
}
