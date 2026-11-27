// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for BlackStar {
    fn try_modify_rewards(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if room.is_none_or(|r| r.room_type != RoomType::Elite) {
            return Ok(());
        }
        rewards.push(Reward::random_relic());
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for BlackStar {}
