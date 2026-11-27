//! The observation as fixed-size arrays: per entity group a row-major `i32` array of ids (for
//! embedding tables; 0 is "none" and padding) and an `f32` array of features, both padded to the
//! group's row count. [`layout`] describes every group, so nothing is spelled out twice.
//!
//! Numbers are divided by fixed scales (given with each feature in the layout) to keep them near
//! the unit range; nothing is clipped.

use crate::actions::{MAX_OPTIONS, MAX_POTIONS, MAX_TARGETS, MAX_TEAMMATES};
use crate::obs::*;
use sts2::core::map::MapPointType;
use sts2::*;

// Row counts. The largest seen in scripted play (`examples/maxima.rs`; the runs with a huge HP
// pool, which pile up cards without bound, aside) are given with each.
/// Draw + discard + exhaust piles, or the deck (36 with weak play; a long run's deck is larger).
pub const MAX_CARDS: usize = 128;
/// 14
pub const MAX_POWERS: usize = 24;
/// 17
pub const MAX_ENEMY_POWERS: usize = 32;
/// 2
pub const MAX_ALLIES: usize = 4;
/// 10
pub const MAX_ORBS: usize = 12;
/// 22
pub const MAX_RELICS: usize = 48;
/// 17
pub const MAX_MAP_ROWS: usize = 20;
pub const MAX_INTENTS: usize = 3;
/// Powers of the other players, all together.
pub const MAX_TEAMMATE_POWERS: usize = 48;
/// Event option keys and text options are hashed into this many ids.
pub const KEY_BUCKETS: usize = 2048;

const CONTEXT_KINDS: usize = 6;
const SELECT_KINDS: usize = 32;
const ROOM_TYPES: usize = 9;
const PILE_TYPES: usize = 7;
const MAP_POINT_TYPES: usize = 9;

/// One id column: its name and how many ids its embedding table needs (ids are `0..vocab`).
#[derive(Clone, Copy, Debug)]
pub struct IdCol {
    pub name: &'static str,
    pub vocab: usize,
}

#[derive(Clone, Debug)]
pub struct Group {
    pub name: &'static str,
    pub rows: usize,
    pub ids: Vec<IdCol>,
    /// Feature names; a `/n` suffix is the scale the value was divided by.
    pub feats: Vec<&'static str>,
}

const CARD_FEATS: [&str; 17] = [
    "present", "upgrade", "cost/3", "has_cost", "costs_x", "star_cost/3", "exhaust", "ethereal", "innate", "unplayable", "retain", "sly", "eternal", "playable", "damage/20", "block/20",
    "enchantment_amount/5",
];

fn card_ids() -> Vec<IdCol> {
    vec![
        IdCol { name: "card", vocab: CardId::COUNT + 1 },
        IdCol { name: "enchantment", vocab: EnchantmentId::COUNT + 1 },
        IdCol { name: "affliction", vocab: AfflictionId::COUNT + 1 },
        IdCol { name: "pile", vocab: PILE_TYPES },
    ]
}

/// Every group of the encoding, in the order [`Encoded`] stores them.
pub fn layout() -> Vec<Group> {
    let mut option_ids = vec![IdCol { name: "kind", vocab: OPTION_KINDS + 1 }];
    option_ids.extend(card_ids());
    option_ids.extend([
        IdCol { name: "relic", vocab: RelicId::COUNT + 1 },
        IdCol { name: "potion", vocab: PotionId::COUNT + 1 },
        IdCol { name: "rest", vocab: REST_OPTIONS + 1 },
        IdCol { name: "key", vocab: KEY_BUCKETS + 1 },
    ]);
    let mut option_feats = CARD_FEATS.to_vec();
    option_feats.extend(["amount/100", "cost/100", "affordable", "on_sale", "locked", "picked", "has_cell", "cell_x/10", "cell_y/10"]);
    vec![
        Group {
            name: "global",
            rows: 1,
            ids: vec![
                IdCol { name: "character", vocab: CharacterId::COUNT + 1 },
                IdCol { name: "context", vocab: CONTEXT_KINDS + 1 },
                IdCol { name: "select_kind", vocab: SELECT_KINDS + 1 },
                IdCol { name: "room_type", vocab: ROOM_TYPES + 1 },
                IdCol { name: "encounter", vocab: EncounterId::COUNT + 1 },
                IdCol { name: "event", vocab: EventId::COUNT + 1 },
                IdCol { name: "boss", vocab: EncounterId::COUNT + 1 },
                IdCol { name: "second_boss", vocab: EncounterId::COUNT + 1 },
                IdCol { name: "choice_pile", vocab: PILE_TYPES },
            ],
            feats: vec![
                "ascension/10", "act/3", "floor/50", "gold/300", "hp/100", "max_hp/100", "hp_fraction", "block/50", "in_combat", "energy/5", "max_energy/5", "stars/10", "turn/10", "round/10",
                "orb_capacity/10", "draw_count/30", "discard_count/30", "exhaust_count/30", "deck_count/40", "potion_slots/5", "incoming_damage/50", "choice_min/5", "choice_max/5",
                "choice_picked/5", "choice_can_skip", "choice_options/20", "event_page/5", "player/4", "players/4", "acting", "ready", "my_choice",
            ],
        },
        Group { name: "hand", rows: crate::actions::MAX_HAND, ids: card_ids(), feats: CARD_FEATS.to_vec() },
        Group { name: "cards", rows: MAX_CARDS, ids: card_ids(), feats: CARD_FEATS.to_vec() },
        Group { name: "powers", rows: MAX_POWERS, ids: vec![IdCol { name: "power", vocab: PowerId::COUNT + 1 }], feats: vec!["present", "amount/10", "debuff"] },
        Group {
            name: "enemies",
            rows: MAX_TARGETS,
            ids: vec![
                IdCol { name: "monster", vocab: MonsterId::COUNT + 1 },
                IdCol { name: "intent_0", vocab: INTENT_KINDS + 1 },
                IdCol { name: "intent_1", vocab: INTENT_KINDS + 1 },
                IdCol { name: "intent_2", vocab: INTENT_KINDS + 1 },
            ],
            feats: vec!["present", "hp/100", "max_hp/100", "hp_fraction", "block/50", "alive", "hittable", "attack_damage/50", "attack_hits/5", "status_cards/5", "intents/3"],
        },
        Group {
            name: "enemy_powers",
            rows: MAX_ENEMY_POWERS,
            ids: vec![IdCol { name: "power", vocab: PowerId::COUNT + 1 }, IdCol { name: "enemy", vocab: MAX_TARGETS + 1 }],
            feats: vec!["present", "amount/10", "debuff"],
        },
        Group { name: "allies", rows: MAX_ALLIES, ids: vec![IdCol { name: "monster", vocab: MonsterId::COUNT + 1 }], feats: vec!["present", "hp/100", "max_hp/100", "block/50", "alive"] },
        Group { name: "orbs", rows: MAX_ORBS, ids: vec![IdCol { name: "orb", vocab: OrbId::COUNT + 1 }], feats: vec!["present", "value/10", "passive/10", "evoke/10"] },
        Group { name: "relics", rows: MAX_RELICS, ids: vec![IdCol { name: "relic", vocab: RelicId::COUNT + 1 }], feats: vec!["present", "has_counter", "counter/10", "used_up"] },
        // One row per belt slot, empty slots included: row `i` is the slot `UsePotion` names.
        Group { name: "potions", rows: MAX_POTIONS, ids: vec![IdCol { name: "potion", vocab: PotionId::COUNT + 1 }], feats: vec!["slot", "filled"] },
        // Row `i` is the option `Select { idx: i }` names.
        Group { name: "options", rows: MAX_OPTIONS, ids: option_ids, feats: option_feats },
        // Row `row * 7 + col`.
        Group {
            name: "map",
            rows: MAX_MAP_ROWS * crate::actions::MAP_COLS,
            ids: vec![IdCol { name: "type", vocab: MAP_POINT_TYPES + 1 }],
            feats: vec!["present", "visited", "current", "reachable", "child_0", "child_1", "child_2", "child_3", "child_4", "child_5", "child_6"],
        },
        // Row `j` is the teammate an action's target `1 + MAX_TARGETS + j` names.
        Group {
            name: "teammates",
            rows: MAX_TEAMMATES,
            ids: vec![IdCol { name: "character", vocab: CharacterId::COUNT + 1 }],
            feats: vec![
                "present", "hp/100", "max_hp/100", "hp_fraction", "block/50", "alive", "gold/300", "deck_count/40", "energy/5", "stars/10", "hand_count/10", "ready", "acting",
                "powers/10", "voted", "vote_col/7", "vote_row/20",
            ],
        },
        Group {
            name: "teammate_powers",
            rows: MAX_TEAMMATE_POWERS,
            ids: vec![IdCol { name: "power", vocab: PowerId::COUNT + 1 }, IdCol { name: "teammate", vocab: MAX_TEAMMATES + 1 }],
            feats: vec!["present", "amount/10", "debuff"],
        },
    ]
}

/// One group's arrays.
#[derive(Clone, Debug, PartialEq)]
pub struct Array {
    /// `rows * id columns`, row-major.
    pub ids: Vec<i32>,
    /// `rows * features`, row-major.
    pub feats: Vec<f32>,
    /// Rows in use (for `potions` and `map`: the number of slots / map rows).
    pub count: i32,
    k: usize,
    f: usize,
    rows: usize,
}

impl Array {
    /// Fills row `row`; false (and nothing written) if it is beyond the group's rows.
    fn set(&mut self, row: usize, ids: &[i32], feats: &[f32]) -> bool {
        if row >= self.rows {
            return false;
        }
        debug_assert!(ids.len() == self.k && feats.len() == self.f, "row shape");
        self.ids[row * self.k..(row + 1) * self.k].copy_from_slice(ids);
        self.feats[row * self.f..(row + 1) * self.f].copy_from_slice(feats);
        true
    }
}

/// The encoded observation: one [`Array`] per group of [`layout`], in that order.
#[derive(Clone, Debug, PartialEq)]
pub struct Encoded {
    pub groups: Vec<Array>,
    /// Entities that did not fit their group's rows (0 unless a cap is exceeded).
    pub overflow: u32,
}

impl Encoded {
    pub fn new() -> Encoded {
        let groups = layout().iter().map(|g| Array { ids: vec![0; g.rows * g.ids.len()], feats: vec![0.0; g.rows * g.feats.len()], count: 0, k: g.ids.len(), f: g.feats.len(), rows: g.rows }).collect();
        Encoded { groups, overflow: 0 }
    }

    fn clear(&mut self) {
        for a in &mut self.groups {
            a.ids.fill(0);
            a.feats.fill(0.0);
            a.count = 0;
        }
        self.overflow = 0;
    }

    /// Appends the rows of `items` to group `gi`.
    fn fill<T>(&mut self, gi: usize, items: &[T], mut row: impl FnMut(usize, &T) -> (Vec<i32>, Vec<f32>)) {
        for (i, item) in items.iter().enumerate() {
            let (ids, feats) = row(i, item);
            if self.groups[gi].set(i, &ids, &feats) {
                self.groups[gi].count += 1;
            } else {
                self.overflow += 1;
            }
        }
    }
}

impl Default for Encoded {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn b(v: bool) -> f32 {
    v as u8 as f32
}

fn card_row(c: Option<&CardObs>) -> ([i32; 4], [f32; 17]) {
    let Some(c) = c else { return ([0; 4], [0.0; 17]) };
    let kw = |bit: u8| b(c.keywords & bit != 0);
    (
        [c.id as i32 + 1, c.enchantment.map_or(0, |e| e.0 as i32 + 1), c.affliction.map_or(0, |a| a.0 as i32 + 1), c.pile as i32],
        [
            1.0,
            c.upgrade as f32,
            c.cost.max(0) as f32 / 3.0,
            b(c.cost >= 0),
            b(c.costs_x),
            c.star_cost.max(0) as f32 / 3.0,
            kw(1),
            kw(2),
            kw(4),
            kw(8),
            kw(16),
            kw(32),
            kw(64),
            b(c.playable),
            c.damage.unwrap_or(0) as f32 / 20.0,
            c.block.unwrap_or(0) as f32 / 20.0,
            c.enchantment.map_or(0, |e| e.1) as f32 / 5.0,
        ],
    )
}

fn key_id(key: &str) -> i32 {
    // FNV-1a: stable across runs and platforms.
    let mut h: u32 = 0x811c9dc5;
    for byte in key.bytes() {
        h = (h ^ byte as u32).wrapping_mul(0x01000193);
    }
    (h % KEY_BUCKETS as u32) as i32 + 1
}

fn power_row(p: &PowerObs) -> [f32; 3] {
    [1.0, p.amount as f32 / 10.0, b(p.debuff)]
}

/// Writes `obs` into `out` (every array is rewritten).
pub fn encode(obs: &Observation, out: &mut Encoded) {
    out.clear();
    let g = &obs.global;
    let ch = obs.choice.as_ref();
    let frac = |hp: i32, max: i32| if max > 0 { hp as f32 / max as f32 } else { 0.0 };
    out.groups[0].set(
        0,
        &[
            g.character as i32 + 1,
            g.context as i32 + 1,
            g.select_kind.map_or(0, |k| k as i32 + 1),
            g.room_type.map_or(0, |r| r as i32 + 1),
            g.encounter.map_or(0, |e| e as i32 + 1),
            g.event.map_or(0, |e| e as i32 + 1),
            g.boss.map_or(0, |e| e as i32 + 1),
            g.second_boss.map_or(0, |e| e as i32 + 1),
            ch.map_or(0, |c| c.pile as i32),
        ],
        &[
            g.ascension as f32 / 10.0,
            g.act as f32 / 3.0,
            g.floor as f32 / 50.0,
            g.gold as f32 / 300.0,
            g.hp as f32 / 100.0,
            g.max_hp as f32 / 100.0,
            frac(g.hp, g.max_hp),
            g.block as f32 / 50.0,
            b(g.in_combat),
            g.energy as f32 / 5.0,
            g.max_energy as f32 / 5.0,
            g.stars as f32 / 10.0,
            g.turn as f32 / 10.0,
            g.round as f32 / 10.0,
            g.orb_capacity as f32 / 10.0,
            g.draw_count as f32 / 30.0,
            g.discard_count as f32 / 30.0,
            g.exhaust_count as f32 / 30.0,
            g.deck_count as f32 / 40.0,
            g.potion_slots as f32 / 5.0,
            g.incoming_damage as f32 / 50.0,
            ch.map_or(0, |c| c.min) as f32 / 5.0,
            ch.map_or(0, |c| c.max) as f32 / 5.0,
            ch.map_or(0, |c| c.picked.len()) as f32 / 5.0,
            ch.is_some_and(|c| c.can_skip) as u8 as f32,
            ch.map_or(0, |c| c.options.len()) as f32 / 20.0,
            g.event_page as f32 / 5.0,
            g.player as f32 / 4.0,
            g.players as f32 / 4.0,
            b(g.acting),
            b(g.ready),
            b(g.my_choice),
        ],
    );
    out.groups[0].count = 1;
    let card = |_: usize, c: &CardObs| {
        let (i, f) = card_row(Some(c));
        (i.to_vec(), f.to_vec())
    };
    out.fill(1, &obs.hand, card);
    out.fill(2, &obs.cards, card);
    out.fill(3, &obs.powers, |_, p| (vec![p.id as i32 + 1], power_row(p).to_vec()));
    out.fill(4, &obs.enemies, |_, e| {
        let intent = |i: usize| e.intents.get(i).map_or(0, |x| x.kind as i32 + 1);
        let damage: i32 = e.intents.iter().map(|i| i.damage.unwrap_or(0) * i.hits.unwrap_or(0).max(0)).sum();
        let hits: i32 = e.intents.iter().map(|i| i.hits.unwrap_or(0).max(0)).sum();
        let status: i32 = e.intents.iter().map(|i| i.cards.unwrap_or(0)).sum();
        (
            vec![e.monster.map_or(0, |m| m as i32 + 1), intent(0), intent(1), intent(2)],
            vec![
                1.0,
                e.hp as f32 / 100.0,
                e.max_hp as f32 / 100.0,
                frac(e.hp, e.max_hp),
                e.block as f32 / 50.0,
                b(e.alive),
                b(e.hittable),
                damage as f32 / 50.0,
                hits as f32 / 5.0,
                status as f32 / 5.0,
                e.intents.len() as f32 / MAX_INTENTS as f32,
            ],
        )
    });
    let enemy_powers: Vec<(usize, &PowerObs)> = obs.enemies.iter().enumerate().flat_map(|(i, e)| e.powers.iter().map(move |p| (i, p))).collect();
    out.fill(5, &enemy_powers, |_, (i, p)| (vec![p.id as i32 + 1, (*i).min(MAX_TARGETS - 1) as i32 + 1], power_row(p).to_vec()));
    out.fill(6, &obs.allies, |_, a| (vec![a.monster.map_or(0, |m| m as i32 + 1)], vec![1.0, a.hp as f32 / 100.0, a.max_hp as f32 / 100.0, a.block as f32 / 50.0, b(a.alive)]));
    out.fill(7, &obs.orbs, |_, o| (vec![o.id as i32 + 1], vec![1.0, o.value as f32 / 10.0, o.passive as f32 / 10.0, o.evoke as f32 / 10.0]));
    out.fill(8, &obs.relics, |_, r| (vec![r.id as i32 + 1], vec![1.0, b(r.counter.is_some()), r.counter.unwrap_or(0) as f32 / 10.0, b(r.used_up)]));
    out.fill(9, &obs.potions, |_, p| (vec![p.map_or(0, |p| p as i32 + 1)], vec![1.0, b(p.is_some())]));
    if let Some(c) = ch {
        out.fill(10, &c.options, |_, o| {
            let (ci, cf) = card_row(o.card.as_ref());
            let mut ids = vec![o.kind as i32 + 1];
            ids.extend(ci);
            ids.extend([o.relic.map_or(0, |r| r as i32 + 1), o.potion.map_or(0, |p| p as i32 + 1), o.rest.map_or(0, |r| rest_index(r) + 1), o.key.as_deref().map_or(0, key_id)]);
            let mut feats = cf.to_vec();
            let (x, y) = o.cell.unwrap_or((0, 0));
            feats.extend([o.amount as f32 / 100.0, o.cost as f32 / 100.0, b(o.affordable), b(o.on_sale), b(o.locked), b(o.picked), b(o.cell.is_some()), x as f32 / 10.0, y as f32 / 10.0]);
            (ids, feats)
        });
    }
    if let Some(m) = &obs.map {
        let cols = crate::actions::MAP_COLS;
        for p in &m.points {
            let mut feats = [0.0f32; 11];
            feats[0] = 1.0;
            feats[1] = b(p.visited);
            feats[2] = b(p.current);
            feats[3] = b(p.reachable);
            for (c, _) in &p.children {
                if (0..cols as i32).contains(c) {
                    feats[4 + *c as usize] = 1.0;
                }
            }
            let in_grid = p.row >= 0 && (0..cols as i32).contains(&p.col);
            if !(in_grid && out.groups[11].set(p.row as usize * cols + p.col as usize, &[map_type_index(p.ty) + 1], &feats)) {
                out.overflow += 1;
            }
        }
        out.groups[11].count = m.rows.min(MAX_MAP_ROWS) as i32;
    }
    out.fill(12, &obs.teammates, |_, t| {
        (
            vec![t.character as i32 + 1],
            vec![
                1.0,
                t.hp as f32 / 100.0,
                t.max_hp as f32 / 100.0,
                frac(t.hp, t.max_hp),
                t.block as f32 / 50.0,
                b(t.alive),
                t.gold as f32 / 300.0,
                t.deck_count as f32 / 40.0,
                t.energy as f32 / 5.0,
                t.stars as f32 / 10.0,
                t.hand_count as f32 / 10.0,
                b(t.ready),
                b(t.acting),
                t.powers.len() as f32 / 10.0,
                b(t.vote.is_some()),
                t.vote.map_or(0, |v| v.0) as f32 / 7.0,
                t.vote.map_or(0, |v| v.1) as f32 / 20.0,
            ],
        )
    });
    let teammate_powers: Vec<(usize, &PowerObs)> = obs.teammates.iter().enumerate().flat_map(|(j, t)| t.powers.iter().map(move |p| (j, p))).collect();
    out.fill(13, &teammate_powers, |_, (j, p)| (vec![p.id as i32 + 1, (*j).min(MAX_TEAMMATES - 1) as i32 + 1], power_row(p).to_vec()));
}

fn rest_index(r: sts2::core::run::rest::RestOption) -> i32 {
    use sts2::core::run::rest::RestOption::*;
    match r {
        Heal => 0,
        Smith { .. } => 1,
        Lift => 2,
        Dig => 3,
        Cook => 4,
        Kindle => 5,
        Clone => 6,
        Hatch => 7,
    }
}

fn map_type_index(t: MapPointType) -> i32 {
    match t {
        MapPointType::Unassigned => 0,
        MapPointType::Unknown => 1,
        MapPointType::Shop => 2,
        MapPointType::Treasure => 3,
        MapPointType::RestSite => 4,
        MapPointType::Monster => 5,
        MapPointType::Elite => 6,
        MapPointType::Boss => 7,
        MapPointType::Ancient => 8,
    }
}
