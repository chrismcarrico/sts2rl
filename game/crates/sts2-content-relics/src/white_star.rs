// PORT-STATUS: stub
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

impl Hooks<RelicRef> for WhiteStar {}

impl RelicBehavior for WhiteStar {
    fn ported(&self) -> bool {
        false
    }
}
