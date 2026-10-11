// PORT-STATUS: stub
//! `JuzuBracelet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/JuzuBracelet.cs`
//
// Hooks overridden in C#: ModifyUnknownMapPointRoomTypes
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class JuzuBracelet : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override IReadOnlySet<RoomType> ModifyUnknownMapPointRoomTypes(IReadOnlySet<RoomType> roomTypes)
//     {
//         HashSet<RoomType> hashSet = new HashSet<RoomType>();
//         foreach (RoomType roomType in roomTypes)
//         {
//             hashSet.Add(roomType);
//         }
//         HashSet<RoomType> hashSet2 = hashSet;
//         hashSet2.Remove(RoomType.Monster);
//         return hashSet2;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JuzuBracelet;

impl Hooks<RelicRef> for JuzuBracelet {}

impl RelicBehavior for JuzuBracelet {
    fn ported(&self) -> bool {
        false
    }
}
