// PORT-STATUS: done
//! `WhiteBeastStatue` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WhiteBeastStatue.cs`
//
// Hooks overridden in C#: ShouldForcePotionReward
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WhiteBeastStatue : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override bool ShouldForcePotionReward(Player player, RoomType roomType)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (!roomType.IsCombatRoom())
//         {
//             return false;
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct WhiteBeastStatue;

hooks! { impl Hooks<RelicRef> for WhiteBeastStatue {
    fn should_force_potion_reward(&self, g: &Game, me: RelicRef, player: PlayerId, room_type: RoomType) -> bool {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return false;
        }
        helpers::is_combat_room(room_type)
    }
}}

impl RelicBehavior for WhiteBeastStatue {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
