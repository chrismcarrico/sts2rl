// PORT-STATUS: done
//! `LavaRock` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LavaRock.cs`
//
// Hooks overridden in C#: TryModifyRewards
// Other overrides: Rarity, ShowCounter
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LavaRock : RelicModel
// {
//     private const string _relicsKey = "Relics";
//     private bool _hasTriggered;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter => false;
//     [SavedProperty]
//     public bool HasTriggered
//     {
//         get
//         {
//             return _hasTriggered;
//         }
//         set
//         {
//             AssertMutable();
//             _hasTriggered = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Relics", 2m));
//     public override bool TryModifyRewards(Player player, List<Reward> rewards, AbstractRoom? room)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (room == null || room.RoomType != RoomType.Boss)
//         {
//             return false;
//         }
//         if (Owner.RunState.CurrentActIndex != 0)
//         {
//             return false;
//         }
//         if (HasTriggered)
//         {
//             return false;
//         }
//         Flash();
//         for (int i = 0; i < DynamicVars["Relics"].IntValue; i++)
//         {
//             rewards.Add(new RelicReward(player));
//         }
//         HasTriggered = true;
//         Status = RelicStatus.Disabled;
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LavaRock;

/// `HasTriggered` (`[SavedProperty]`)
pub const HAS_TRIGGERED: usize = 0;

hooks! { impl Hooks<RelicRef> for LavaRock {
    fn try_modify_rewards(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if room.is_none_or(|r| r.room_type != RoomType::Boss) {
            return Ok(());
        }
        if cx.act_index != 0 {
            return Ok(());
        }
        if cx.relic(me).expect("relic").state[HAS_TRIGGERED] != 0 {
            return Ok(());
        }
        for _ in 0..cx.relic_var(RelicId::LavaRock, Var::Relics).trunc_i32() {
            rewards.push(Reward::random_relic());
        }
        cx.relic_mut(me).expect("relic").state[HAS_TRIGGERED] = 1;
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for LavaRock {}
