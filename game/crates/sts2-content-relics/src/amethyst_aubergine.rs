// PORT-STATUS: done
//! `AmethystAubergine` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/AmethystAubergine.cs`
//
// Hooks overridden in C#: TryModifyRewards, AfterModifyingRewards
// Other overrides: Rarity, IsAllowedInShops, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class AmethystAubergine : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool IsAllowedInShops => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(15));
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
//         if (room == null)
//         {
//             return false;
//         }
//         if (!room.RoomType.IsCombatRoom())
//         {
//             return false;
//         }
//         if (room.RoomType == RoomType.Boss && player.RunState.CurrentActIndex >= player.RunState.Acts.Count - 1)
//         {
//             return false;
//         }
//         rewards.Add(new GoldReward(DynamicVars.Gold.IntValue, player));
//         return true;
//     }
//     public override Task AfterModifyingRewards()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct AmethystAubergine;

hooks! { impl Hooks<RelicRef> for AmethystAubergine {
    fn try_modify_rewards(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(_me) {
            return Ok(());
        }
        let Some(room) = room else { return Ok(()) };
        if !helpers::is_combat_room(room.room_type) {
            return Ok(());
        }
        if room.room_type == RoomType::Boss && cx.act_index >= cx.run().acts.len() as i32 - 1 {
            return Ok(());
        }
        let gold = cx.relic_var(RelicId::AmethystAubergine, Var::Gold).trunc_i32();
        rewards.push(Reward::gold(gold));
        *modified = true;
        Ok(())
    }
    // DROPPED(AfterModifyingRewards): Flash only.
}}

impl RelicBehavior for AmethystAubergine {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
