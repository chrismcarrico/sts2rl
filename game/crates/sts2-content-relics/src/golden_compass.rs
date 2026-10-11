// PORT-STATUS: stub
//! `GoldenCompass` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GoldenCompass.cs`
//
// Hooks overridden in C#: ModifyGeneratedMap, ModifyUnknownMapPointRoomTypes
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GoldenCompass : RelicModel
// {
//     private int _goldenPathAct = -1;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     [SavedProperty]
//     public int GoldenPathAct
//     {
//         get
//         {
//             return _goldenPathAct;
//         }
//         set
//         {
//             AssertMutable();
//             _goldenPathAct = value;
//         }
//     }
//     public override async Task AfterObtained()
//     {
//         GoldenPathAct = Owner.RunState.CurrentActIndex;
//         await RunManager.Instance.GenerateMap();
//     }
//     public override ActMap ModifyGeneratedMap(IRunState runState, ActMap map, int actIndex)
//     {
//         if (GoldenPathAct != actIndex)
//         {
//             return map;
//         }
//         return new GoldenPathActMap(runState);
//     }
//     public override IReadOnlySet<RoomType> ModifyUnknownMapPointRoomTypes(IReadOnlySet<RoomType> roomTypes)
//     {
//         if (GoldenPathAct != Owner.RunState.CurrentActIndex)
//         {
//             return roomTypes;
//         }
//         return new HashSet<RoomType> { RoomType.Event };
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GoldenCompass;

impl Hooks<RelicRef> for GoldenCompass {}

impl RelicBehavior for GoldenCompass {
    fn ported(&self) -> bool {
        false
    }
}
