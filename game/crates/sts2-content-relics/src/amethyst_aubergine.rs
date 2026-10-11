// PORT-STATUS: stub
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

pub struct AmethystAubergine;

impl Hooks<RelicRef> for AmethystAubergine {}

impl RelicBehavior for AmethystAubergine {
    fn ported(&self) -> bool {
        false
    }
}
