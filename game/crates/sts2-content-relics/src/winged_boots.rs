// PORT-STATUS: done
//! `WingedBoots` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WingedBoots.cs`
//
// Hooks overridden in C#: ShouldAllowFreeTravel, AfterRoomEntered
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WingedBoots : RelicModel
// {
//     private const string _roomsKey = "Rooms";
//     private const int _roomCount = 3;
//     private int _timesUsed;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool IsUsedUp => TimesUsed >= 3;
//     public override bool ShowCounter => !IsUsedUp;
//     public override int DisplayAmount => 3 - TimesUsed;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Rooms", 3m));
//     [SavedProperty]
//     public int TimesUsed
//     {
//         get
//         {
//             return _timesUsed;
//         }
//         set
//         {
//             AssertMutable();
//             _timesUsed = value;
//             DynamicVars["Rooms"].BaseValue = 3 - _timesUsed;
//             InvokeDisplayAmountChanged();
//             CheckIfUsedUp();
//         }
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.Count == 1;
//     }
//     public override bool ShouldAllowFreeTravel()
//     {
//         return !IsUsedUp;
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (IsUsedUp)
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.RunState.CurrentRoomCount > 1)
//         {
//             return Task.CompletedTask;
//         }
//         if (!(Owner.RunState is RunState runState))
//         {
//             return Task.CompletedTask;
//         }
//         if (runState.VisitedMapCoords.Count <= 1)
//         {
//             return Task.CompletedTask;
//         }
//         IReadOnlyList<MapCoord> visitedMapCoords = runState.VisitedMapCoords;
//         MapCoord coord = visitedMapCoords[visitedMapCoords.Count - 2];
//         MapPoint point = runState.Map.GetPoint(coord);
//         if (point == null)
//         {
//             return Task.CompletedTask;
//         }
//         MapPoint currentMapPoint = Owner.RunState.CurrentMapPoint;
//         if (currentMapPoint == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (point.Children.Contains(currentMapPoint))
//         {
//             return Task.CompletedTask;
//         }
//         TimesUsed++;
//         return Task.CompletedTask;
//     }
//     private void CheckIfUsedUp()
//     {
//         if (IsUsedUp)
//         {
//             Status = RelicStatus.Disabled;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WingedBoots;

/// `TimesUsed` (`[SavedProperty]`)
const TIMES_USED: usize = 0;
/// `_roomCount`
const ROOM_COUNT: i32 = 3;

fn used_up(g: &Game, me: RelicRef) -> bool {
    g.relic(me).unwrap().state[TIMES_USED] >= ROOM_COUNT
}

hooks! { impl Hooks<RelicRef> for WingedBoots {
    fn should_allow_free_travel(&self, g: &Game, me: RelicRef) -> bool {
        !used_up(g, me)
    }
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        if used_up(cx.g, me) {
            return Ok(());
        }
        // `Owner.RunState is RunState` (a sandbox has no run).
        if !cx.in_run() {
            return Ok(());
        }
        // `Owner.RunState.CurrentRoomCount > 1`: a combat started by an event sits on top of the event room.
        if matches!(cx.run().after_combat, Some(run::types::AfterCombat::Event { .. })) {
            return Ok(());
        }
        let visited_map_coords = &cx.run().visited;
        if visited_map_coords.len() <= 1 {
            return Ok(());
        }
        let coord = visited_map_coords[visited_map_coords.len() - 2];
        let Some(map) = cx.run().map.as_ref() else { return Ok(()) };
        let Some(point) = map.get_point(coord.col, coord.row) else { return Ok(()) };
        let Some(current_map_point) = run::current_map_point(cx.g) else { return Ok(()) };
        if map.p(point).children.contains(&current_map_point) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[TIMES_USED] += 1;
        Ok(())
    }
}}

impl RelicBehavior for WingedBoots {
    /// `DynamicVars["Rooms"].BaseValue = 3 - _timesUsed`
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        vec![("Rooms", sts2_core::view::TextVar::Int(ROOM_COUNT - inst.map_or(0, |r| r.state[TIMES_USED])))]
    }
    /// `runState.Players.Count == 1`
    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `return runState.Players.Count == 1;`
        g.players.len() == 1
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        used_up(g, me)
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if used_up(g, me) {
            return None;
        }
        Some(ROOM_COUNT - g.relic(me).unwrap().state[TIMES_USED])
    }
}
