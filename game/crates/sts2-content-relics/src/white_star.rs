// PORT-STATUS: done
//! `WhiteStar` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WhiteStar.cs`
//
// Hooks overridden in C#: TryModifyRewards
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WhiteStar : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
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
//         rewards.Add(new CardReward(CardCreationOptions.ForRoom(Owner, RoomType.Boss), 3, player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct WhiteStar;

hooks! { impl Hooks<RelicRef> for WhiteStar {
    fn try_modify_rewards(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(_me) {
            return Ok(());
        }
        if room.is_none_or(|r| r.room_type != RoomType::Elite) {
            return Ok(());
        }
        rewards.push(Reward::cards(CardCreationOptions::for_room(cx.g, cx.owner(_me), RoomType::Boss), 3));
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for WhiteStar {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
