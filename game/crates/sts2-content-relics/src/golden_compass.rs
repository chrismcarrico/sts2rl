// PORT-STATUS: blocked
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

/// `GoldenPathAct` (`[SavedProperty]`, initially -1), stored as `index + 1`.
pub const GOLDEN_PATH_ACT_PLUS_ONE: usize = 0;

fn golden_path_act(g: &Game, me: RelicRef) -> i32 {
    g.relic(me).map_or(0, |r| r.state[GOLDEN_PATH_ACT_PLUS_ONE]) - 1
}

hooks! { impl Hooks<RelicRef> for GoldenCompass {
    fn modify_generated_map(&self, cx: &mut Cx, me: RelicRef, act_index: i32) -> R {
        if golden_path_act(cx.g, me) != act_index {
            return Ok(());
        }
        // BLOCKED(core): golden-path-map. `return new GoldenPathActMap(runState)` needs a constructor
        // for that fixed single-column map (`ActMap`'s point builders are private).
        Ok(())
    }
    fn modify_unknown_map_point_room_types(&self, g: &Game, me: RelicRef, types: Vec<RoomType>) -> Vec<RoomType> {
        if golden_path_act(g, me) != g.act_index {
            return types;
        }
        vec![RoomType::Event]
    }
}}

impl RelicBehavior for GoldenCompass {
    fn ported(&self) -> bool {
        false
    }
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        cx.relic_mut(me).expect("relic").state[GOLDEN_PATH_ACT_PLUS_ONE] = cx.act_index + 1;
        // BLOCKED(core): golden-path-map. `await RunManager.Instance.GenerateMap()` (`run::generate_map` is private).
        Ok(())
    }
}
