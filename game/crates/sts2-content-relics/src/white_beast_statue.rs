// PORT-STATUS: stub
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

pub struct WhiteBeastStatue;

impl Hooks<RelicRef> for WhiteBeastStatue {}

impl RelicBehavior for WhiteBeastStatue {
    fn ported(&self) -> bool {
        false
    }
}
