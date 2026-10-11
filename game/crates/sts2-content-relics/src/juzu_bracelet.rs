// PORT-STATUS: done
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

use crate::helpers_relics_run as helpers;

pub struct JuzuBracelet;

hooks! { impl Hooks<RelicRef> for JuzuBracelet {
    fn modify_unknown_map_point_room_types(&self, _g: &Game, _me: RelicRef, types: Vec<RoomType>) -> Vec<RoomType> {
        let mut types = types;
        types.retain(|t| *t != RoomType::Monster);
        types
    }
}}

impl RelicBehavior for JuzuBracelet {
    fn is_allowed(&self, g: &Game) -> bool {
        helpers::is_before_act3_treasure_chest(g)
    }
}
