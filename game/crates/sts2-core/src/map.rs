//! Port of `MegaCrit.Sts2.Core.Map`: `StandardActMap`, `MapPathPruning`, `MapPostProcessing`.
//!
//! `MapPoint` has reference identity in C#, and its `HashSet<MapPoint>` parent/child sets are
//! iterated after removals, so sets here are [`SlotSet`]s (which reproduce .NET's slot order).


use serde::{Deserialize, Serialize};

use crate::dotnet::slotset::SlotSet;
use crate::dotnet::{introsort, Rng};
use crate::gen::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MapPointType {
    Unassigned,
    Unknown,
    Shop,
    Treasure,
    RestSite,
    Monster,
    Elite,
    Boss,
    Ancient,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MapCoord {
    pub col: i32,
    pub row: i32,
}

/// Index of a point in `ActMap::points`.
pub type PointId = u16;

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MapPoint {
    pub coord: MapCoord,
    pub ty: MapPointType,
    pub can_be_modified: bool,
    pub parents: SlotSet<PointId>,
    pub children: SlotSet<PointId>,
    /// Quest cards marking this point (`MapPoint.Quests`), by card id.
    pub quests: Vec<CardId>,
}

/// `MapPointTypeCounts`
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct MapPointTypeCounts {
    pub num_elites: i32,
    pub num_shops: i32,
    pub num_unknowns: i32,
    pub num_rests: i32,
    pub types_that_ignore_rules: Vec<MapPointType>,
}

impl MapPointTypeCounts {
    pub fn new(unknowns: i32, rests: i32, ascension: u8) -> MapPointTypeCounts {
        // (int)Math.Round(5f * (SwarmingElites ? 1.6f : 1f))
        let mult: f32 = if ascension >= 1 { 1.6 } else { 1.0 };
        let num_elites = crate::dotnet::round::round_half_even((5f32 * mult) as f64) as i32;
        MapPointTypeCounts { num_elites, num_shops: 3, num_unknowns: unknowns, num_rests: rests, types_that_ignore_rules: Vec::new() }
    }
    /// `StandardRandomUnknownCount`
    pub fn standard_random_unknown_count(rng: &mut Rng) -> i32 {
        rng.next_gaussian_int(12, 1, 10, 14)
    }
}

/// `ActModel.GetMapPointTypes(mapRng)` per act.
pub fn act_map_point_types(act: ActId, rng: &mut Rng, ascension: u8) -> MapPointTypeCounts {
    match act {
        ActId::Overgrowth | ActId::Underdocks => {
            let rests = rng.next_gaussian_int(7, 1, 6, 7);
            let unknowns = MapPointTypeCounts::standard_random_unknown_count(rng);
            MapPointTypeCounts::new(unknowns, rests, ascension)
        }
        ActId::Hive => {
            let rests = rng.next_gaussian_int(6, 1, 6, 7);
            let unknowns = MapPointTypeCounts::standard_random_unknown_count(rng) - 1;
            MapPointTypeCounts::new(unknowns, rests, ascension)
        }
        ActId::Glory => {
            let rests = rng.next_int_range(5, 7);
            let unknowns = MapPointTypeCounts::standard_random_unknown_count(rng) - 1;
            MapPointTypeCounts::new(unknowns, rests, ascension)
        }
    }
}

/// `ActModel.BaseNumberOfRooms`
pub fn act_base_number_of_rooms(act: ActId) -> i32 {
    match act {
        ActId::Overgrowth | ActId::Underdocks => 15,
        ActId::Hive => 14,
        ActId::Glory => 13,
    }
}

pub const MAP_WIDTH: usize = 7;

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct ActMap {
    pub points: Vec<MapPoint>,
    /// `Grid[col, row]`, stored column-major: `grid[col * rows + row]`.
    pub grid: Vec<Option<PointId>>,
    pub cols: usize,
    pub rows: usize,
    pub boss: PointId,
    pub start: PointId,
    pub second_boss: Option<PointId>,
    pub start_points: SlotSet<PointId>,
}

impl ActMap {
    #[inline]
    pub fn at(&self, col: usize, row: usize) -> Option<PointId> {
        self.grid[col * self.rows + row]
    }
    #[inline]
    fn set(&mut self, col: usize, row: usize, v: Option<PointId>) {
        self.grid[col * self.rows + row] = v;
    }
    #[inline]
    pub fn p(&self, id: PointId) -> &MapPoint {
        &self.points[id as usize]
    }
    #[inline]
    fn pm(&mut self, id: PointId) -> &mut MapPoint {
        &mut self.points[id as usize]
    }

    fn new_point(&mut self, col: i32, row: i32) -> PointId {
        self.points.push(MapPoint {
            coord: MapCoord { col, row },
            ty: MapPointType::Unassigned,
            can_be_modified: true,
            parents: SlotSet::new(),
            children: SlotSet::new(),
            quests: Vec::new(),
        });
        (self.points.len() - 1) as PointId
    }

    /// `ActMap.GetPoint(col, row)`
    pub fn get_point(&self, col: i32, row: i32) -> Option<PointId> {
        let b = self.p(self.boss).coord;
        if col == b.col && row == b.row {
            return Some(self.boss);
        }
        if let Some(sb) = self.second_boss {
            let c = self.p(sb).coord;
            if col == c.col && row == c.row {
                return Some(sb);
            }
        }
        let s = self.p(self.start).coord;
        if col == s.col && row == s.row {
            return Some(self.start);
        }
        if col >= 0 && (col as usize) < self.cols && row >= 0 && (row as usize) < self.rows {
            return self.at(col as usize, row as usize);
        }
        None
    }

    /// `ActMap.GetAllMapPoints()`: grid points, column by column.
    pub fn all_map_points(&self) -> Vec<PointId> {
        let mut out = Vec::new();
        for c in 0..self.cols {
            for r in 0..self.rows {
                if let Some(p) = self.at(c, r) {
                    out.push(p);
                }
            }
        }
        out
    }

    /// `ActMap.GetPointsInRow(row)`
    pub fn points_in_row(&self, row: i32) -> Vec<PointId> {
        if row < 0 || row as usize >= self.rows {
            return Vec::new();
        }
        (0..self.cols).filter_map(|c| self.at(c, row as usize)).collect()
    }

    fn add_child(&mut self, parent: PointId, child: PointId) {
        self.pm(parent).children.insert(child);
        self.pm(child).parents.insert(parent);
    }
    fn remove_child(&mut self, parent: PointId, child: PointId) {
        self.pm(parent).children.remove(&child);
        self.pm(child).parents.remove(&parent);
    }

    fn get_or_create_point(&mut self, col: i32, row: i32) -> PointId {
        if let Some(p) = self.get_point(col, row) {
            return p;
        }
        let p = self.new_point(col, row);
        self.set(col as usize, row as usize, Some(p));
        p
    }

    /// `List<MapPoint>.StableShuffle(rng)`: sort by coord (col, row), then Fisher-Yates.
    fn stable_shuffle_points(&self, list: &mut [PointId], rng: &mut Rng) {
        introsort::sort_by(list, |a, b| self.p(*a).coord.cmp(&self.p(*b).coord));
        rng.shuffle(list);
    }
}

/// Parameters of `StandardActMap`'s constructor.
#[derive(Clone, Debug)]
pub struct MapParams {
    pub act: ActId,
    pub ascension: u8,
    pub replace_treasure_with_elites: bool,
    pub has_second_boss: bool,
    pub counts_override: Option<MapPointTypeCounts>,
    pub enable_pruning: bool,
}

/// `new StandardActMap(mapRng, actModel, isMultiplayer: false, ...)`
// MP-APPROX: co-op runs use the single-player map too; the `isMultiplayer` branch of the generator
// is not preserved.
pub fn generate_standard(rng: &mut Rng, params: &MapParams) -> ActMap {
    let map_length = (act_base_number_of_rooms(params.act) + 1) as usize;
    let mut m = ActMap {
        points: Vec::new(),
        grid: vec![None; MAP_WIDTH * map_length],
        cols: MAP_WIDTH,
        rows: map_length,
        boss: 0,
        start: 0,
        second_boss: None,
        start_points: SlotSet::new(),
    };
    let counts = match &params.counts_override {
        Some(c) => c.clone(),
        None => act_map_point_types(params.act, rng, params.ascension),
    };
    let mid = (MAP_WIDTH / 2) as i32;
    m.boss = m.new_point(mid, map_length as i32);
    m.start = m.new_point(mid, 0);
    if params.has_second_boss {
        m.second_boss = Some(m.new_point(mid, map_length as i32 + 1));
    }
    generate_map(&mut m, rng, map_length);
    assign_point_types(&mut m, rng, &counts, map_length, params.replace_treasure_with_elites);
    if params.enable_pruning {
        prune_and_repair(&mut m, &counts, rng, map_length);
    }
    center_grid(&mut m);
    spread_adjacent_map_points(&mut m);
    straighten_paths(&mut m);
    m
}

fn has_invalid_crossover(m: &ActMap, current: PointId, target_x: i32) -> bool {
    let cur = m.p(current).coord;
    let num = target_x - cur.col;
    if num == 0 || num == 7 {
        return false;
    }
    let Some(other) = m.at(target_x as usize, cur.row as usize) else { return false };
    let oc = m.p(other).coord;
    for &child in m.p(other).children.iter() {
        let num2 = m.p(child).coord.col - oc.col;
        if num2 == -num {
            return true;
        }
    }
    false
}

fn generate_next_coord(m: &ActMap, rng: &mut Rng, current: PointId) -> MapCoord {
    let cur = m.p(current).coord;
    let col = cur.col;
    let left = (col - 1).max(0);
    let right = (col + 1).min(6);
    let mut list = [-1i32, 0, 1];
    // StableShuffle: sort, then shuffle.
    introsort::sort(&mut list);
    rng.shuffle(&mut list);
    for item in list {
        let row = cur.row + 1;
        let target = match item {
            -1 => left,
            0 => col,
            _ => right,
        };
        if !has_invalid_crossover(m, current, target) {
            return MapCoord { col: target, row };
        }
    }
    panic!("Cannot find next node: seed={}", rng.seed());
}

fn path_generate(m: &mut ActMap, rng: &mut Rng, starting: PointId, map_length: usize) {
    let mut point = starting;
    while (m.p(point).coord.row as usize) < map_length - 1 {
        let coord = generate_next_coord(m, rng, point);
        let next = m.get_or_create_point(coord.col, coord.row);
        m.add_child(point, next);
        point = next;
    }
}

fn generate_map(m: &mut ActMap, rng: &mut Rng, map_length: usize) {
    for i in 0..7 {
        let mut p = m.get_or_create_point(rng.next_int_range(0, 7), 1);
        if i == 1 {
            while m.start_points.contains(&p) {
                p = m.get_or_create_point(rng.next_int_range(0, 7), 1);
            }
        }
        m.start_points.insert(p);
        path_generate(m, rng, p, map_length);
    }
    let boss = m.boss;
    for p in m.points_in_row(m.rows as i32 - 1) {
        m.add_child(p, boss);
    }
    if let Some(sb) = m.second_boss {
        m.add_child(boss, sb);
    }
    let start = m.start;
    for p in m.points_in_row(1) {
        m.add_child(start, p);
    }
}

const LOWER_RESTRICTIONS: [MapPointType; 2] = [MapPointType::RestSite, MapPointType::Elite];
const UPPER_RESTRICTIONS: [MapPointType; 1] = [MapPointType::RestSite];
const PARENT_RESTRICTIONS: [MapPointType; 4] = [MapPointType::Elite, MapPointType::RestSite, MapPointType::Treasure, MapPointType::Shop];
const CHILD_RESTRICTIONS: [MapPointType; 4] = [MapPointType::Elite, MapPointType::RestSite, MapPointType::Treasure, MapPointType::Shop];
const SIBLING_RESTRICTIONS: [MapPointType; 5] =
    [MapPointType::RestSite, MapPointType::Monster, MapPointType::Unknown, MapPointType::Elite, MapPointType::Shop];

/// `StandardActMap.IsValidPointType`
pub fn is_valid_point_type(m: &ActMap, ty: MapPointType, point: PointId, map_length: usize) -> bool {
    let pt = m.p(point);
    // IsValidForUpper
    if pt.coord.row >= map_length as i32 - 3 && UPPER_RESTRICTIONS.contains(&ty) {
        return false;
    }
    // IsValidForLower
    if pt.coord.row < 6 && LOWER_RESTRICTIONS.contains(&ty) {
        return false;
    }
    // IsValidWithParents (parents and children)
    if PARENT_RESTRICTIONS.contains(&ty) && pt.parents.iter().chain(pt.children.iter()).any(|p| m.p(*p).ty == ty) {
        return false;
    }
    // IsValidWithChildren
    if CHILD_RESTRICTIONS.contains(&ty) && pt.children.iter().any(|p| m.p(*p).ty == ty) {
        return false;
    }
    // IsValidWithSiblings
    if SIBLING_RESTRICTIONS.contains(&ty) {
        for &parent in pt.parents.iter() {
            for &sib in m.p(parent).children.iter() {
                if sib != point && m.p(sib).ty == ty {
                    return false;
                }
            }
        }
    }
    true
}

fn next_valid_point_type(m: &ActMap, queue: &mut std::collections::VecDeque<MapPointType>, point: PointId, counts: &MapPointTypeCounts, map_length: usize) -> MapPointType {
    for _ in 0..queue.len() {
        let ty = queue.pop_front().expect("queue non-empty");
        if counts.types_that_ignore_rules.contains(&ty) {
            return ty;
        }
        if is_valid_point_type(m, ty, point, map_length) {
            return ty;
        }
        queue.push_back(ty);
    }
    MapPointType::Unassigned
}

fn assign_point_types(m: &mut ActMap, rng: &mut Rng, counts: &MapPointTypeCounts, map_length: usize, replace_treasure_with_elites: bool) {
    assign_point_types_with(m, rng, counts, map_length, Some(if replace_treasure_with_elites { MapPointType::Elite } else { MapPointType::Treasure }));
}

/// `AssignPointTypes`; `mid_row_type` is what the row seven below the top becomes (`None` for
/// `SpoilsActMap`, whose single treasure point is placed by the hourglass generator).
fn assign_point_types_with(m: &mut ActMap, rng: &mut Rng, counts: &MapPointTypeCounts, map_length: usize, mid_row_type: Option<MapPointType>) {
    let rows = m.rows as i32;
    for p in m.points_in_row(rows - 1) {
        m.pm(p).ty = MapPointType::RestSite;
        m.pm(p).can_be_modified = false;
    }
    if let Some(mid_ty) = mid_row_type {
        for p in m.points_in_row(rows - 7) {
            m.pm(p).ty = mid_ty;
            m.pm(p).can_be_modified = false;
        }
    }
    for p in m.points_in_row(1) {
        m.pm(p).ty = MapPointType::Monster;
        m.pm(p).can_be_modified = false;
    }
    let mut queue = std::collections::VecDeque::new();
    for _ in 0..counts.num_rests {
        queue.push_back(MapPointType::RestSite);
    }
    for _ in 0..counts.num_shops {
        queue.push_back(MapPointType::Shop);
    }
    for _ in 0..counts.num_elites {
        queue.push_back(MapPointType::Elite);
    }
    for _ in 0..counts.num_unknowns {
        queue.push_back(MapPointType::Unknown);
    }
    // AssignRemainingTypesToRandomPoints
    for _ in 0..3 {
        if queue.is_empty() {
            break;
        }
        let mut list: Vec<PointId> = m.all_map_points().into_iter().filter(|p| m.p(*p).ty == MapPointType::Unassigned).collect();
        m.stable_shuffle_points(&mut list, rng);
        for p in list {
            if queue.is_empty() {
                break;
            }
            let ty = next_valid_point_type(m, &mut queue, p, counts, map_length);
            m.pm(p).ty = ty;
        }
    }
    for p in m.all_map_points() {
        if m.p(p).ty == MapPointType::Unassigned {
            m.pm(p).ty = MapPointType::Monster;
        }
    }
    let (boss, start) = (m.boss, m.start);
    m.pm(boss).ty = MapPointType::Boss;
    m.pm(start).ty = MapPointType::Ancient;
    if let Some(sb) = m.second_boss {
        m.pm(sb).ty = MapPointType::Boss;
    }
}

// ------------------------------------------------------------------ GoldenPathActMap

/// `new GoldenPathActMap(runState)`: one fixed column of sixteen rooms.
pub fn golden_path() -> ActMap {
    const TYPES: [MapPointType; 16] = [
        MapPointType::Monster,
        MapPointType::Unknown,
        MapPointType::Monster,
        MapPointType::RestSite,
        MapPointType::Monster,
        MapPointType::RestSite,
        MapPointType::Unknown,
        MapPointType::Treasure,
        MapPointType::Unknown,
        MapPointType::Treasure,
        MapPointType::Unknown,
        MapPointType::Shop,
        MapPointType::Elite,
        MapPointType::RestSite,
        MapPointType::Elite,
        MapPointType::RestSite,
    ];
    let rows = TYPES.len() + 1;
    let mut m = ActMap { points: Vec::new(), grid: vec![None; MAP_WIDTH * rows], cols: MAP_WIDTH, rows, boss: 0, start: 0, second_boss: None, start_points: SlotSet::new() };
    let mid = (MAP_WIDTH / 2) as i32;
    m.boss = m.new_point(mid, rows as i32);
    m.start = m.new_point(mid, 0);
    let (boss, start) = (m.boss, m.start);
    m.pm(boss).ty = MapPointType::Boss;
    m.pm(start).ty = MapPointType::Ancient;
    let mut prev: Option<PointId> = None;
    let mut first = 0;
    for (i, ty) in TYPES.iter().enumerate() {
        let p = m.get_or_create_point(3, i as i32 + 1);
        m.pm(p).ty = *ty;
        match prev {
            Some(q) => m.add_child(q, p),
            None => first = p,
        }
        prev = Some(p);
    }
    m.start_points.insert(first);
    m.add_child(prev.expect("points"), boss);
    m.add_child(start, first);
    m
}

// ------------------------------------------------------------------ SpoilsActMap

/// `new SpoilsActMap(runState)`: the hourglass map that funnels every path through one treasure
/// room. Uses its own `"spoils_map"` RNG and no post-processing.
pub fn generate_spoils(seed: u32, act: ActId, ascension: u8) -> ActMap {
    let map_length = (act_base_number_of_rooms(act) + 1) as usize;
    let mut rng = Rng::named(seed, "spoils_map");
    let counts = act_map_point_types(act, &mut rng, ascension);
    let mut m = ActMap {
        points: Vec::new(),
        grid: vec![None; MAP_WIDTH * map_length],
        cols: MAP_WIDTH,
        rows: map_length,
        boss: 0,
        start: 0,
        second_boss: None,
        start_points: SlotSet::new(),
    };
    let mid = (MAP_WIDTH / 2) as i32;
    let treasure_row = map_length as i32 - 7;
    m.boss = m.new_point(mid, map_length as i32);
    m.start = m.new_point(mid, 0);
    // GenerateHourglassMap
    assert!(treasure_row > 0 && treasure_row < map_length as i32, "Treasure row is out of bounds for SpoilsActMap");
    for i in 0..7 {
        let mut p = m.get_or_create_point(rng.next_int_range(0, 7), 1);
        if i == 1 {
            while m.start_points.contains(&p) {
                p = m.get_or_create_point(rng.next_int_range(0, 7), 1);
            }
        }
        m.start_points.insert(p);
        // PathGenerate
        let mut point = p;
        while (m.p(point).coord.row as usize) < map_length - 1 {
            let coord = spoils_next_coord(&m, &mut rng, point, treasure_row, map_length as i32);
            let next = m.get_or_create_point(coord.col, coord.row);
            m.add_child(point, next);
            point = next;
        }
    }
    let treasure = m.get_or_create_point(mid, treasure_row);
    m.pm(treasure).ty = MapPointType::Treasure;
    m.pm(treasure).can_be_modified = false;
    for stray in m.points_in_row(treasure_row) {
        if stray == treasure {
            continue;
        }
        // RedirectToTreasure
        for parent in m.p(stray).parents.iter().copied().collect::<Vec<_>>() {
            m.remove_child(parent, stray);
            m.add_child(parent, treasure);
        }
        for child in m.p(stray).children.iter().copied().collect::<Vec<_>>() {
            m.remove_child(stray, child);
            m.add_child(treasure, child);
        }
        let c = m.p(stray).coord;
        m.set(c.col as usize, c.row as usize, None);
    }
    // ConnectRowToBoss / ConnectRowToStart
    let (boss, start) = (m.boss, m.start);
    for col in 0..m.cols {
        if let Some(p) = m.at(col, map_length - 1) {
            if !m.p(p).children.contains(&boss) {
                m.add_child(p, boss);
            }
        }
    }
    for col in 0..m.cols {
        if let Some(p) = m.at(col, 1) {
            if !m.p(start).children.contains(&p) {
                m.add_child(start, p);
            }
        }
    }
    assign_point_types_with(&mut m, &mut rng, &counts, map_length, None);
    prune_and_repair(&mut m, &counts, &mut rng, map_length);
    m
}

/// `SpoilsActMap.GenerateNextCoord`
fn spoils_next_coord(m: &ActMap, rng: &mut Rng, current: PointId, treasure_row: i32, map_length: i32) -> MapCoord {
    let cur = m.p(current).coord;
    let row = cur.row + 1;
    let center = (m.cols / 2) as i32;
    // GetAllowedColumnsForRow
    let (min_col, max_col) = {
        let val = (row - treasure_row).abs();
        let val2 = map_length - 1 - row;
        let val3 = center.min(val2.max(0) + 1);
        let num2 = center.min(val.min(val3));
        ((center - num2).max(0), (center + num2).min(6))
    };
    let mut list: Vec<i32> = vec![-1, 0, 1];
    let num2 = treasure_row - cur.row;
    if num2 > 3 || num2 <= 0 {
        introsort::sort(&mut list);
        rng.shuffle(&mut list);
    } else {
        // BuildCenteredPriorityList
        let sign = (center - cur.col).signum();
        list.clear();
        if sign != 0 {
            list.push(sign);
        }
        list.push(0);
        if sign != 0 {
            list.push(-sign);
        }
        if !list.contains(&-1) {
            list.push(-1);
        }
        if !list.contains(&1) {
            list.push(1);
        }
    }
    for dir in list {
        // GetNextColumn
        let next_col = match dir {
            -1 => (cur.col - 1).max(0),
            0 => cur.col,
            1 => (cur.col + 1).min(6),
            _ => cur.col,
        };
        if next_col < min_col || next_col > max_col || has_invalid_crossover(m, current, next_col) {
            continue;
        }
        let point = m.get_point(next_col, row);
        let parents_ok = match point {
            None => true,
            Some(p) => m.p(p).parents.contains(&current) || m.p(p).parents.len() < 3,
        };
        let children_ok = current == m.start || m.p(current).children.len() < 3 || point.is_some_and(|p| m.p(current).children.contains(&p));
        if parents_ok && children_ok {
            assert!((next_col - cur.col).abs() <= 1, "Invalid step from ({}, {}) to column {next_col}", cur.col, cur.row);
            return MapCoord { col: next_col, row };
        }
    }
    let mut num3 = center.clamp(min_col, max_col);
    if (num3 - cur.col).abs() > 1 {
        num3 = (cur.col + (num3 - cur.col).signum()).clamp(min_col, max_col);
    }
    if has_invalid_crossover(m, current, num3) {
        num3 = cur.col.clamp(min_col, max_col);
    }
    assert!((num3 - cur.col).abs() <= 1, "Fallback step from ({}, {}) to column {num3} exceeds adjacency", cur.col, cur.row);
    MapCoord { col: num3, row }
}

// ------------------------------------------------------------------ MapPathPruning

fn prune_and_repair(m: &mut ActMap, counts: &MapPointTypeCounts, rng: &mut Rng, map_length: usize) {
    for _ in 0..3 {
        prune_duplicate_segments(m, rng);
        if !repair_pruned_point_types(m, counts, rng, map_length) {
            break;
        }
    }
}

fn repair_pruned_point_types(m: &mut ActMap, counts: &MapPointTypeCounts, rng: &mut Rng, map_length: usize) -> bool {
    let mut flag = false;
    flag |= repair_point_type(m, MapPointType::Shop, counts.num_shops, rng, map_length);
    flag |= repair_point_type(m, MapPointType::Elite, counts.num_elites, rng, map_length);
    flag |= repair_point_type(m, MapPointType::RestSite, counts.num_rests, rng, map_length);
    flag | repair_point_type(m, MapPointType::Unknown, counts.num_unknowns, rng, map_length)
}

fn repair_point_type(m: &mut ActMap, ty: MapPointType, target_count: i32, rng: &mut Rng, map_length: usize) -> bool {
    let have = m.all_map_points().iter().filter(|p| m.p(**p).ty == ty).count() as i32;
    let mut missing = target_count - have;
    if missing <= 0 {
        return false;
    }
    let mut result = false;
    let mut list: Vec<PointId> = m.all_map_points().into_iter().filter(|p| m.p(*p).ty == MapPointType::Monster && m.p(*p).can_be_modified).collect();
    m.stable_shuffle_points(&mut list, rng);
    for p in list {
        if missing == 0 {
            break;
        }
        if is_valid_point_type(m, ty, p, map_length) {
            m.pm(p).ty = ty;
            missing -= 1;
            result = true;
        }
    }
    result
}

fn prune_duplicate_segments(m: &mut ActMap, rng: &mut Rng) {
    let mut iterations = 0;
    let mut matching = find_matching_segments(m);
    while prune_paths(m, &mut matching, rng) {
        iterations += 1;
        assert!(iterations <= 50, "Unable to prune matching segments in {iterations} iterations");
        matching = find_matching_segments(m);
    }
}

/// `GenerateSegmentKey`
fn segment_key(m: &ActMap, segment: &[PointId]) -> String {
    let first = m.p(segment[0]).coord;
    let last = m.p(segment[segment.len() - 1]).coord;
    let mut s = if first.row == 0 { format!("{}-{},{}-", first.row, last.col, last.row) } else { format!("{},{}-{},{}-", first.col, first.row, last.col, last.row) };
    let types: Vec<String> = segment.iter().map(|p| (m.p(*p).ty as i32).to_string()).collect();
    s.push_str(&types.join(","));
    s
}

/// The same information as [`segment_key`] in a compact form: equal exactly when the strings are.
fn write_compact_key(m: &ActMap, segment: &[PointId], out: &mut Vec<u8>) {
    let first = m.p(segment[0]).coord;
    let last = m.p(segment[segment.len() - 1]).coord;
    if first.row == 0 {
        out.extend_from_slice(&[0, 0xff, last.col as u8, last.row as u8]);
    } else {
        out.extend_from_slice(&[first.row as u8, first.col as u8, last.col as u8, last.row as u8]);
    }
    out.extend(segment.iter().map(|p| m.p(*p).ty as u8));
}

/// A small multiplicative hasher: the maps below are only probed, never iterated in hash order.
#[derive(Default)]
struct FastHasher(u64);
impl std::hash::Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        // Eight bytes per round; keys are short (a header plus one byte per map row).
        let mut chunks = bytes.chunks_exact(8);
        for c in &mut chunks {
            let v = u64::from_le_bytes(c.try_into().expect("8 bytes"));
            self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        let rest = chunks.remainder();
        if !rest.is_empty() {
            let mut buf = [0u8; 8];
            buf[..rest.len()].copy_from_slice(rest);
            let v = u64::from_le_bytes(buf) ^ ((rest.len() as u64) << 56);
            self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    fn write_u16(&mut self, v: u16) {
        self.0 = (self.0.rotate_left(5) ^ v as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_usize(&mut self, v: usize) {
        self.0 = (self.0.rotate_left(5) ^ v as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}
type FastBuild = std::hash::BuildHasherDefault<FastHasher>;

/// The segments accepted under one key, with their interior (index, node) pairs for the overlap test.
#[derive(Default)]
struct SegmentGroup {
    list: Vec<Vec<PointId>>,
    interior: Vec<(u16, PointId)>,
}

#[derive(Default)]
struct SegmentTable {
    index: std::collections::HashMap<Box<[u8]>, usize, FastBuild>,
    groups: Vec<SegmentGroup>,
    key: Vec<u8>,
}

/// `FindMatchingSegments`: groups of same-keyed, non-overlapping segments (key order is ordinal).
///
/// The C# walks every root-to-boss path and offers each of its segments to a dictionary; a
/// segment is kept unless it overlaps one already kept under its key. Paths are visited here in
/// the same depth-first order. A segment (an exact node sequence) offered a second time is always
/// rejected, because it overlaps its first occurrence or whatever rejected that one, so for each
/// path only the segments ending beyond the prefix shared with the previous path are offered.
fn find_matching_segments(m: &ActMap) -> Vec<Vec<Vec<PointId>>> {
    let mut table = SegmentTable::default();
    // Depth-first walk with an explicit stack of (node, next child index).
    let mut path: Vec<PointId> = vec![m.start];
    let mut next_child: Vec<usize> = vec![0];
    // Index of the first node of `path` that was not part of the previously completed path.
    let mut fresh_from = 0usize;
    // Nodes whose subtree has been walked completely.
    let mut done: Vec<bool> = vec![false; m.points.len()];
    while let Some(&cur) = path.last() {
        let depth = path.len() - 1;
        if m.p(cur).ty == MapPointType::Boss {
            // Segments that start at or below a node whose whole subtree was enumerated before were
            // all offered then (start/end validity depends only on the nodes themselves).
            let starts_end = (fresh_from..path.len()).find(|&k| done[path[k] as usize]).unwrap_or(path.len());
            offer_path_segments(m, &path, fresh_from, starts_end, &mut table);
            path.pop();
            next_child.pop();
            fresh_from = path.len();
            continue;
        }
        let k = next_child[depth];
        match m.p(cur).children.iter().nth(k).copied() {
            Some(child) => {
                next_child[depth] = k + 1;
                path.push(child);
                next_child.push(0);
            }
            None => {
                done[cur as usize] = true;
                path.pop();
                next_child.pop();
                fresh_from = fresh_from.min(path.len());
            }
        }
    }
    // Dictionary order in the C# is ordinal by the string key.
    let mut out: Vec<(String, Vec<Vec<PointId>>)> = table.groups.into_iter().filter(|g| g.list.len() > 1).map(|g| (segment_key(m, &g.list[0]), g.list)).collect();
    out.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    out.into_iter().map(|(_, l)| l).collect()
}

/// `AddSegmentsToDictionary` for one path, skipping segments that end inside the shared prefix.
fn offer_path_segments(m: &ActMap, path: &[PointId], fresh_from: usize, starts_end: usize, table: &mut SegmentTable) {
    for i in 0..path.len().saturating_sub(1).min(starts_end) {
        let sp = m.p(path[i]);
        // IsValidSegmentStartMapPoint
        if !(sp.children.len() > 1 || sp.coord.row == 0) {
            continue;
        }
        let first_j = 2.max(fresh_from.saturating_sub(i));
        for j in first_j..path.len() - i {
            let end = path[i + j];
            // IsValidSegmentEndMapPoint
            if m.p(end).parents.len() < 2 {
                continue;
            }
            let seg = &path[i..=i + j];
            table.key.clear();
            write_compact_key(m, seg, &mut table.key);
            let gi = match table.index.get(table.key.as_slice()) {
                Some(&gi) => gi,
                None => {
                    table.groups.push(SegmentGroup::default());
                    table.index.insert(table.key.clone().into_boxed_slice(), table.groups.len() - 1);
                    table.groups.len() - 1
                }
            };
            let group = &mut table.groups[gi];
            // `OverlappingSegment` against every kept segment: same key means same length, so two
            // segments overlap iff they share an interior node at the same index.
            let overlaps = (1..seg.len() - 1).any(|k| group.interior.contains(&(k as u16, seg[k])));
            if !overlaps {
                group.interior.extend((1..seg.len() - 1).map(|k| (k as u16, seg[k])));
                group.list.push(seg.to_vec());
            }
        }
    }
}

fn is_in_map(m: &ActMap, p: PointId) -> bool {
    let pt = m.p(p);
    if m.at(pt.coord.col as usize, pt.coord.row as usize).is_none() && pt.ty != MapPointType::Ancient {
        return pt.ty == MapPointType::Boss;
    }
    true
}

fn is_removed(m: &ActMap, p: PointId) -> bool {
    let c = m.p(p).coord;
    m.at(c.col as usize, c.row as usize).is_none()
}

fn remove_point(m: &mut ActMap, p: PointId) {
    let c = m.p(p).coord;
    m.set(c.col as usize, c.row as usize, None);
    m.start_points.remove(&p);
    for child in m.p(p).children.to_vec() {
        m.remove_child(p, child);
    }
    for parent in m.p(p).parents.to_vec() {
        m.remove_child(parent, p);
    }
}

fn prune_segment(m: &mut ActMap, segment: &[PointId]) -> bool {
    let mut result = false;
    for i in 0..segment.len() - 1 {
        let mp = segment[i];
        if !is_in_map(m, mp) {
            return true;
        }
        {
            let pt = m.p(mp);
            if pt.children.len() > 1 || pt.parents.len() > 1 || pt.parents.iter().any(|n| m.p(*n).children.len() == 1 && !is_removed(m, *n)) {
                continue;
            }
        }
        let rest = &segment[i..];
        if !rest.iter().any(|n| m.p(*n).children.len() > 1 && m.p(*n).parents.len() == 1) {
            if m.p(segment[segment.len() - 1]).parents.len() == 1 {
                return false;
            }
            if !m.p(mp).children.iter().filter(|c| !segment.contains(c)).any(|c| m.p(*c).parents.len() == 1) {
                remove_point(m, mp);
                result = true;
            }
        }
    }
    result
}

fn prune_all_but_last(m: &mut ActMap, matches: &[Vec<PointId>]) -> i32 {
    let mut num = 0;
    for seg in matches {
        if num == matches.len() as i32 - 1 {
            return num;
        }
        if prune_segment(m, seg) {
            num += 1;
        }
    }
    num
}

fn break_a_parent_child_relationship_in_segment(m: &mut ActMap, segment: &[PointId]) -> bool {
    let mut result = false;
    for i in 0..segment.len() - 1 {
        let mp = segment[i];
        if m.p(mp).children.len() >= 2 {
            let next = segment[i + 1];
            if m.p(next).parents.len() != 1 {
                m.remove_child(mp, next);
                result = true;
            }
        }
    }
    result
}

fn prune_paths(m: &mut ActMap, matching: &mut [Vec<Vec<PointId>>], rng: &mut Rng) -> bool {
    for group in matching.iter_mut() {
        rng.shuffle(group);
        if prune_all_but_last(m, group) != 0 {
            return true;
        }
        for seg in group.iter() {
            if break_a_parent_child_relationship_in_segment(m, seg) {
                return true;
            }
        }
    }
    false
}

// ------------------------------------------------------------------ MapPostProcessing

fn is_column_empty(m: &ActMap, col: usize) -> bool {
    (0..m.rows).all(|r| m.at(col, r).is_none())
}

fn center_grid(m: &mut ActMap) {
    let (length, rows) = (m.cols, m.rows);
    let left_empty = is_column_empty(m, 0) && is_column_empty(m, 1);
    let right_empty = is_column_empty(m, length - 1) && is_column_empty(m, length - 2);
    let shift: i32 = if left_empty && !right_empty {
        -1
    } else if !left_empty && right_empty {
        1
    } else {
        0
    };
    if shift == 0 {
        return;
    }
    if shift > 0 {
        for r in 0..rows {
            for c in (0..length).rev() {
                let p = m.at(c, r);
                m.set(c, r, None);
                let nc = c as i32 + shift;
                if (nc as usize) < length {
                    m.set(nc as usize, r, p);
                    if let Some(p) = p {
                        m.pm(p).coord.col = nc;
                    }
                }
            }
        }
    } else {
        for r in 0..rows {
            for c in 0..length {
                let p = m.at(c, r);
                m.set(c, r, None);
                let nc = c as i32 + shift;
                if nc >= 0 {
                    m.set(nc as usize, r, p);
                    if let Some(p) = p {
                        m.pm(p).coord.col = nc;
                    }
                }
            }
        }
    }
}

fn neighbor_allowed(column: i32, total: i32) -> Vec<i32> {
    (-1..=1).map(|i| column + i).filter(|n| *n >= 0 && *n < total).collect()
}

fn allowed_positions(m: &ActMap, node: PointId, total: i32) -> Vec<i32> {
    let mut set: Vec<i32> = (0..total).collect();
    let pt = m.p(node);
    for &parent in pt.parents.iter() {
        let allowed = neighbor_allowed(m.p(parent).coord.col, total);
        set.retain(|v| allowed.contains(v));
    }
    for &child in pt.children.iter() {
        let allowed = neighbor_allowed(m.p(child).coord.col, total);
        set.retain(|v| allowed.contains(v));
    }
    set
}

fn compute_gap(m: &ActMap, candidate_col: i32, row_nodes: &[PointId], current: PointId) -> i32 {
    let mut num = i32::MAX;
    for &n in row_nodes {
        if n != current {
            num = num.min((candidate_col - m.p(n).coord.col).abs());
        }
    }
    num
}

fn spread_adjacent_map_points(m: &mut ActMap) {
    let (length, rows) = (m.cols, m.rows);
    for r in 0..rows {
        let list: Vec<PointId> = (0..length).filter_map(|c| m.at(c, r)).collect();
        loop {
            let mut changed = false;
            for &item in &list {
                let col = m.p(item).coord.col;
                let allowed = allowed_positions(m, item, length as i32);
                let gap = compute_gap(m, col, &list, item);
                let mut best_col = col;
                let mut best_gap = gap;
                for pos in allowed {
                    let occupant = m.at(pos as usize, r);
                    if pos != col && (occupant.is_none() || occupant == Some(item)) {
                        let g = compute_gap(m, pos, &list, item);
                        if g > best_gap {
                            best_col = pos;
                            best_gap = g;
                        }
                    }
                }
                if best_col != col {
                    m.set(col as usize, r, None);
                    m.set(best_col as usize, r, Some(item));
                    m.pm(item).coord.col = best_col;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
}

fn straighten_paths(m: &mut ActMap) {
    let (length, rows) = (m.cols, m.rows);
    for r in 0..rows {
        for c in 0..length {
            let Some(p) = m.at(c, r) else { continue };
            let pt = m.p(p);
            if pt.parents.len() != 1 || pt.children.len() != 1 {
                continue;
            }
            let parent = *pt.parents.first().expect("one parent");
            let child = *pt.children.first().expect("one child");
            let col = pt.coord.col;
            let (cc, pc) = (m.p(child).coord.col, m.p(parent).coord.col);
            let lean_left = col < cc && col < pc;
            let lean_right = col > cc && col > pc;
            if lean_left && c < length - 1 {
                let nc = c + 1;
                if m.at(nc, r).is_some() {
                    continue;
                }
                m.pm(p).coord.col = nc as i32;
                m.set(c, r, None);
                m.set(nc, r, Some(p));
            }
            if lean_right && c > 0 {
                let nc = c - 1;
                if m.at(nc, r).is_none() {
                    m.pm(p).coord.col = nc as i32;
                    m.set(c, r, None);
                    m.set(nc, r, Some(p));
                }
            }
        }
    }
}
