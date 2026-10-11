// PORT-STATUS: done
//! `FurCoat` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FurCoat.cs`
//
// Hooks overridden in C#: ModifyGeneratedMapLate, BeforeCombatStart, AfterCreatureAddedToCombat
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FurCoat : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _furCoatActIndex = -1;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     [SavedProperty]
//     public int FurCoatActIndex
//     {
//         get
//         {
//             return _furCoatActIndex;
//         }
//         set
//         {
//             AssertMutable();
//             _furCoatActIndex = value;
//         }
//     }
//     [SavedProperty]
//     private int[] FurCoatCoordCols { get; set; } = Array.Empty<int>();
//     [SavedProperty]
//     private int[] FurCoatCoordRows { get; set; } = Array.Empty<int>();
//     [SavedProperty]
//     private bool FurCoatCoordsSet { get; set; }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", 7m));
//     public override Task AfterObtained()
//     {
//         FurCoatActIndex = Owner.RunState.CurrentActIndex;
//         AddMarkedRooms(Owner.RunState.Map);
//         return Task.CompletedTask;
//     }
//     public override ActMap ModifyGeneratedMapLate(IRunState runState, ActMap map, int actIndex)
//     {
//         return AddMarkedRooms(map);
//     }
//     private ActMap AddMarkedRooms(ActMap map)
//     {
//         if (Owner.RunState.CurrentActIndex != FurCoatActIndex)
//         {
//             return map;
//         }
//         List<MapCoord> markedCoords = GetMarkedCoords();
//         bool flag = markedCoords == null;
//         if (!flag)
//         {
//             flag = !markedCoords.TrueForAll((MapCoord c) => map.HasPoint(c) && (map.GetPoint(c).PointType == MapPointType.Monster || map.GetPoint(c).PointType == MapPointType.Elite));
//         }
//         if (flag)
//         {
//             Rng rng = new Rng(Owner, Id);
//             List<MapPoint> list = map.GetAllMapPoints().Where((MapPoint p) =>
//             {
//                 MapPointType pointType = p.PointType;
//                 return (uint)(pointType - 5) <= 1u && !p.Quests.Any((AbstractModel q) => q is FurCoat);
//             }).ToList();
//             list.UnstableShuffle(rng);
//             int intValue = DynamicVars["Combats"].IntValue;
//             List<MapPoint> list2 = list.Take(intValue).ToList();
//             FurCoatCoordCols = new int[list2.Count];
//             FurCoatCoordRows = new int[list2.Count];
//             for (int num = 0; num < list2.Count; num++)
//             {
//                 FurCoatCoordCols[num] = list2[num].coord.col;
//                 FurCoatCoordRows[num] = list2[num].coord.row;
//             }
//             FurCoatCoordsSet = true;
//             foreach (MapPoint item in list2)
//             {
//                 item.AddQuest(this);
//             }
//         }
//         else
//         {
//             foreach (MapCoord item2 in markedCoords)
//             {
//                 MapPoint point = map.GetPoint(item2);
//                 if (point == null)
//                 {
//                     throw new InvalidOperationException($"Loaded a fur coat map with coordinate {item2}, but the generated map does not contain that coordinate!");
//                 }
//                 point.AddQuest(this);
//             }
//         }
//         return map;
//     }
//     public override async Task BeforeCombatStart()
//     {
//         List<MapCoord> markedCoords = GetMarkedCoords();
//         if (markedCoords == null || !markedCoords.Contains(Owner.RunState.CurrentMapPoint.coord))
//         {
//             return;
//         }
//         Flash();
//         IReadOnlyList<Creature> hittableEnemies = Owner.Creature.CombatState.HittableEnemies;
//         VfxCmd.PlayOnCreatureCenters(hittableEnemies, "vfx/vfx_bite");
//         foreach (Creature item in hittableEnemies)
//         {
//             await CreatureCmd.SetCurrentHp(item, 1m);
//         }
//     }
//     public override async Task AfterCreatureAddedToCombat(Creature creature)
//     {
//         if (creature.Side == CombatSide.Enemy)
//         {
//             List<MapCoord> markedCoords = GetMarkedCoords();
//             if (markedCoords != null && markedCoords.Contains(Owner.RunState.CurrentMapPoint.coord))
//             {
//                 Flash();
//                 VfxCmd.PlayOnCreatureCenter(creature, "vfx/vfx_bite");
//                 await CreatureCmd.SetCurrentHp(creature, 1m);
//             }
//         }
//     }
//     public List<MapCoord>? GetMarkedCoords()
//     {
//         if (!FurCoatCoordsSet)
//         {
//             return null;
//         }
//         List<MapCoord> list = new List<MapCoord>();
//         for (int i = 0; i < FurCoatCoordCols.Length; i++)
//         {
//             list.Add(new MapCoord
//             {
//                 col = FurCoatCoordCols[i],
//                 row = FurCoatCoordRows[i]
//             });
//         }
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::map::{MapCoord, MapPointType};

pub struct FurCoat;

/// `FurCoatActIndex` (`[SavedProperty]`, initially -1), stored as `index + 1`.
pub const ACT_INDEX_PLUS_ONE: usize = 0;
/// `FurCoatCoordsSet` and the length of `FurCoatCoordCols/Rows`: 0 = not set, else `count + 1`.
pub const COORD_COUNT_PLUS_ONE: usize = 1;
/// `FurCoatCoordCols[i]` / `FurCoatCoordRows[i]`: two coords per slot from this slot on, each
/// packed as `col << 8 | row` in 16 bits (at most 7 coords, so 4 slots).
pub const COORDS: usize = 2;

// DROPPED: `MapPoint.AddQuest(this)`: the quest marker is map UI. Its only gameplay read is the
// `!p.Quests.Any(q => q is FurCoat)` filter, which can only exclude points marked by another Fur
// Coat on the same (freshly generated or never-marked) map; that cannot happen with one player.

/// `GetMarkedCoords()`
pub fn marked_coords(g: &Game, me: RelicRef) -> Option<Vec<MapCoord>> {
    let st = g.relic(me)?.state;
    if st[COORD_COUNT_PLUS_ONE] == 0 {
        return None;
    }
    let n = (st[COORD_COUNT_PLUS_ONE] - 1) as usize;
    Some(
        (0..n)
            .map(|i| {
                let packed = (st[COORDS + i / 2] as u32 >> (16 * (i % 2))) & 0xFFFF;
                MapCoord { col: (packed >> 8) as i32, row: (packed & 0xFF) as i32 }
            })
            .collect(),
    )
}

fn set_marked_coords(g: &mut Game, me: RelicRef, coords: &[MapCoord]) {
    let st = &mut g.relic_mut(me).expect("relic").state;
    for s in st[COORDS..].iter_mut() {
        *s = 0;
    }
    for (i, c) in coords.iter().enumerate() {
        let packed = ((c.col as u32 & 0xFF) << 8) | (c.row as u32 & 0xFF);
        st[COORDS + i / 2] = (st[COORDS + i / 2] as u32 | (packed << (16 * (i % 2)))) as i32;
    }
    st[COORD_COUNT_PLUS_ONE] = coords.len() as i32 + 1;
}

/// `AddMarkedRooms(map)` (the map is `RunState.Map`, edited in place).
fn add_marked_rooms(g: &mut Game, me: RelicRef) {
    if g.act_index != g.relic(me).expect("relic").state[ACT_INDEX_PLUS_ONE] - 1 {
        return;
    }
    let Some(map) = g.run().map.as_ref() else { return };
    let is_combat_point = |ty: MapPointType| matches!(ty, MapPointType::Monster | MapPointType::Elite);
    let marked = marked_coords(g, me);
    let mut flag = marked.is_none();
    if let Some(marked) = &marked {
        flag = !marked.iter().all(|c| map.get_point(c.col, c.row).is_some_and(|p| is_combat_point(map.p(p).ty)));
    }
    if flag {
        // `new Rng(Owner, Id)`: `(uint)((int)Seed + playerSlotIndex + hash(Id.Entry))`, slot 0.
        let mut rng = Rng::new(g.seed.wrapping_add(sts2_core::dotnet::hash::deterministic_hash_code(RelicId::FurCoat.slug()) as u32));
        let mut list: Vec<MapCoord> = map.all_map_points().into_iter().filter(|p| is_combat_point(map.p(*p).ty)).map(|p| map.p(p).coord).collect();
        rng.shuffle(&mut list);
        let count = g.relic_var(RelicId::FurCoat, Var::Combats).trunc_i32() as usize;
        list.truncate(count);
        set_marked_coords(g, me, &list);
    } else {
        // The coordinates were validated above; marking the points is UI only.
    }
}

fn at_marked_point(g: &Game, me: RelicRef) -> bool {
    if !g.in_run() {
        return false;
    }
    let Some(marked) = marked_coords(g, me) else { return false };
    // `Owner.RunState.CurrentMapPoint.coord`
    let Some(current) = g.run().visited.last() else { return false };
    marked.contains(current)
}

hooks! { impl Hooks<RelicRef> for FurCoat {
    fn modify_generated_map_late(&self, cx: &mut Cx, me: RelicRef, _act_index: i32) -> R {
        add_marked_rooms(cx.g, me);
        Ok(())
    }
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        if !at_marked_point(cx.g, me) {
            return Ok(());
        }
        let enemies = cx.hittable_enemies();
        for item in enemies {
            CreatureCmd::set_current_hp(cx, item, Dec::ONE)?;
        }
        Ok(())
    }
    fn after_creature_added_to_combat(&self, cx: &mut Cx, me: RelicRef, creature: CreatureId) -> R {
        if cx.creature(creature).side == CombatSide::Enemy && at_marked_point(cx.g, me) {
            CreatureCmd::set_current_hp(cx, creature, Dec::ONE)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for FurCoat {
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        cx.relic_mut(me).expect("relic").state[ACT_INDEX_PLUS_ONE] = cx.act_index + 1;
        if cx.in_run() {
            add_marked_rooms(cx.g, me);
        }
        Ok(())
    }
}
