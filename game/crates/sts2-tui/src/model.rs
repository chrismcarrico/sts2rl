//! The screen model: what the current decision offers, as focus regions of entries.
//!
//! Both rendering and input are driven by a [`Screen`] built from the simulator state and
//! its legal actions, so what is drawn as selectable is exactly what the keys can do.

use sts2::core::exec::{ChoiceItem, ChoiceRequest, SelectKind};
use sts2::core::map::MapCoord;
use sts2::*;

/// What activating an entry does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    None,
    Do(Action),
    /// Needs a target: one action per legal target, in enemy order.
    Target(Vec<Action>),
    /// Opens a small menu (potions: use / discard).
    Menu(Vec<(String, Act)>),
}

impl Act {
    pub fn is_none(&self) -> bool {
        matches!(self, Act::None)
    }
    fn collect(&self, out: &mut Vec<Action>) {
        match self {
            Act::None => {}
            Act::Do(a) => out.push(*a),
            Act::Target(v) => out.extend(v.iter().copied()),
            Act::Menu(m) => m.iter().for_each(|(_, a)| a.collect(out)),
        }
    }
}

/// What an entry shows (and what its detail popup describes).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    Card(CardUid),
    /// A bundle of cards (`cards[start..start+len]` of the request).
    Bundle(Vec<CardUid>),
    Relic(RelicId),
    Potion(PotionId),
    Creature(CreatureId),
    MapNode(MapCoord),
    /// A non-card option of the pending choice (index into `ChoiceRequest.items`).
    Item(usize),
    /// A cell of a grid screen (the Crystal Sphere), by column and row.
    Cell { x: u8, y: u8 },
    Button(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub thing: Thing,
    pub act: Act,
    /// Already picked in a multi-pick selection.
    pub picked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RegionKind {
    Hand,
    Enemies,
    Allies,
    Potions,
    Options,
    /// A two-dimensional board; `Region::cols` is its width.
    Grid,
    Buttons,
    MapNodes,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub kind: RegionKind,
    pub entries: Vec<Entry>,
    /// Row length when the entries form a grid (row-major), else 0.
    pub cols: usize,
}

impl Region {
    pub fn new(kind: RegionKind, entries: Vec<Entry>) -> Region {
        Region { kind, entries, cols: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScreenKind {
    Map,
    Combat,
    Choice(SelectKind),
    /// Run over, or a finished sandbox combat.
    Over { victory: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub kind: ScreenKind,
    /// Non-empty regions in tab order; the first is the primary one (number keys pick from it).
    pub regions: Vec<Region>,
}

fn potion_use_label(g: &Game, id: PotionId) -> String {
    let key = match sts2::core::registry::potion_b(id).target_type(g, id) {
        TargetType::AnyEnemy | TargetType::AllEnemies | TargetType::RandomEnemy | TargetType::TargetedNoCreature => "POTION_POPUP.throw",
        _ => "POTION_POPUP.drink",
    };
    crate::loc::raw("gameplay_ui", key).to_string()
}

fn needs_target(a: &Action) -> bool {
    match a {
        Action::PlayCard { target, .. } => target.is_some(),
        Action::UsePotion { target, .. } => target.is_some_and(|t| t != CreatureId::PLAYER),
        _ => false,
    }
}

fn act_of(mut actions: Vec<Action>) -> Act {
    match actions.len() {
        0 => Act::None,
        1 if !needs_target(&actions[0]) => Act::Do(actions.remove(0)),
        _ => Act::Target(actions),
    }
}

/// One entry per held potion, with a use / discard menu built from the legal actions.
fn potion_entries(g: &Game, legal: &[Action]) -> Vec<Entry> {
    g.player
        .potions
        .iter()
        .enumerate()
        .filter_map(|(slot, p)| p.as_ref().map(|p| (slot, p)))
        .map(|(slot, p)| {
            let uses: Vec<Action> = legal.iter().copied().filter(|a| matches!(a, Action::UsePotion { slot: s, .. } if *s as usize == slot)).collect();
            let mut menu = Vec::new();
            if !uses.is_empty() {
                menu.push((potion_use_label(g, p.id), act_of(uses)));
            }
            if let Some(d) = legal.iter().copied().find(|a| matches!(a, Action::DiscardPotion { slot: s } if *s as usize == slot)) {
                menu.push((crate::loc::raw("gameplay_ui", "POTION_POPUP.discard").to_string(), Act::Do(d)));
            }
            Entry { thing: Thing::Potion(p.id), act: if menu.is_empty() { Act::None } else { Act::Menu(menu) }, picked: false }
        })
        .collect()
}

/// True for kinds whose options are cards chosen from `ChoiceRequest.cards`.
pub fn is_card_choice(req: &ChoiceRequest) -> bool {
    !req.cards.is_empty()
}

/// The text of the skip / leave / proceed button for a choice.
pub fn skip_label(kind: SelectKind) -> &'static str {
    match kind {
        SelectKind::Rewards | SelectKind::RestSite => "Proceed",
        SelectKind::Shop => "Leave",
        SelectKind::DiscardPotion => "Cancel",
        SelectKind::Treasure => "Leave it",
        _ => "Skip",
    }
}

impl Screen {
    pub fn build(sim: &Sim, legal: &[Action]) -> Screen {
        let g = &sim.g;
        let mut regions: Vec<Region> = Vec::new();
        let kind = match sim.context() {
            Context::Map => {
                let mut coords: Vec<MapCoord> = legal
                    .iter()
                    .filter_map(|a| match a {
                        Action::Travel { col, row } => Some(MapCoord { col: *col as i32, row: *row as i32 }),
                        _ => None,
                    })
                    .collect();
                coords.sort_by_key(|c| (c.col, c.row));
                coords.dedup();
                regions.push(Region::new(
                    RegionKind::MapNodes,
                    coords.into_iter().map(|c| Entry { thing: Thing::MapNode(c), act: Act::Do(Action::Travel { col: c.col as i8, row: c.row as i8 }), picked: false }).collect(),
                ));
                regions.push(Region::new(RegionKind::Potions, potion_entries(g, legal)));
                ScreenKind::Map
            }
            Context::CombatPlay => {
                let c = g.combat();
                let hand = c
                    .hand
                    .iter()
                    .enumerate()
                    .map(|(i, &uid)| {
                        let acts: Vec<Action> = legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { hand, .. } if *hand as usize == i)).collect();
                        Entry { thing: Thing::Card(uid), act: act_of(acts), picked: false }
                    })
                    .collect();
                regions.push(Region::new(RegionKind::Hand, hand));
                regions.push(Region::new(
                    RegionKind::Enemies,
                    c.enemies.iter().filter(|e| g.is_alive(**e)).map(|&e| Entry { thing: Thing::Creature(e), act: Act::None, picked: false }).collect(),
                ));
                regions.push(Region::new(RegionKind::Allies, c.allies.iter().map(|&a| Entry { thing: Thing::Creature(a), act: Act::None, picked: false }).collect()));
                let potions = potion_entries(g, legal);
                regions.push(Region::new(RegionKind::Potions, potions));
                let end = if legal.contains(&Action::EndTurn) { Act::Do(Action::EndTurn) } else { Act::None };
                regions.push(Region::new(RegionKind::Buttons, vec![Entry { thing: Thing::Button("End Turn".into()), act: end, picked: false }]));
                ScreenKind::Combat
            }
            Context::Choice(kind) => {
                let (req, partial) = sim.pending_choice().expect("choice context without a pending choice");
                // Activating an option picks it; activating a picked one takes the pick back.
                let sel = |i: usize| -> Act {
                    let a = Action::Select { idx: i as u16 };
                    let d = Action::Deselect { idx: i as u16 };
                    if legal.contains(&a) {
                        Act::Do(a)
                    } else if legal.contains(&d) {
                        Act::Do(d)
                    } else {
                        Act::None
                    }
                };
                let mut entries = Vec::new();
                let mut buttons = Vec::new();
                if let Some(sphere) = crate::text::sphere_of(req) {
                    // The Crystal Sphere: the whole board is a grid; only fogged cells can be divined.
                    let w = sphere.rows.first().map_or(0, |r| r.len());
                    let mut cells = Vec::with_capacity(w * sphere.rows.len());
                    for y in 0..sphere.rows.len() {
                        for x in 0..w {
                            let idx = req.items.iter().position(|i| *i == ChoiceItem::Cell { x: x as u8, y: y as u8 });
                            cells.push(Entry { thing: Thing::Cell { x: x as u8, y: y as u8 }, act: idx.map_or(Act::None, &sel), picked: false });
                        }
                    }
                    let mut grid = Region::new(RegionKind::Grid, cells);
                    grid.cols = w;
                    regions.push(grid);
                    for (i, item) in req.items.iter().enumerate() {
                        if let ChoiceItem::Text(t) = item {
                            buttons.push(Entry { thing: Thing::Button(crate::text::text_label(t)), act: sel(i), picked: false });
                        }
                    }
                } else if !req.groups.is_empty() {
                    let mut start = 0usize;
                    for (i, len) in req.groups.iter().enumerate() {
                        let end = (start + *len as usize).min(req.cards.len());
                        entries.push(Entry { thing: Thing::Bundle(req.cards[start..end].to_vec()), act: sel(i), picked: partial.contains(&(i as u16)) });
                        start = end;
                    }
                } else {
                    let n = req.cards.len().max(req.items.len()).max(req.option_count as usize);
                    for i in 0..n {
                        let thing = if i < req.cards.len() {
                            Thing::Card(req.cards[i])
                        } else if i < req.items.len() {
                            Thing::Item(i)
                        } else {
                            Thing::Button(format!("Option {}", i + 1))
                        };
                        // Items that carry a card or relic show it directly.
                        let thing = match (&thing, req.items.get(i)) {
                            (Thing::Item(_), Some(ChoiceItem::Card(c))) => Thing::Card(*c),
                            _ => thing,
                        };
                        entries.push(Entry { thing, act: sel(i), picked: partial.contains(&(i as u16)) });
                    }
                }
                regions.push(Region::new(RegionKind::Options, entries));
                if legal.contains(&Action::Confirm) {
                    buttons.push(Entry { thing: Thing::Button("Confirm".into()), act: Act::Do(Action::Confirm), picked: false });
                }
                if legal.contains(&Action::Skip) {
                    buttons.push(Entry { thing: Thing::Button(skip_label(kind).into()), act: Act::Do(Action::Skip), picked: false });
                }
                regions.push(Region::new(RegionKind::Buttons, buttons));
                // The potion belt stays usable on room screens, and outside combat under the
                // selection overlays they open.
                if kind.is_room_screen() || legal.iter().any(|a| matches!(a, Action::UsePotion { .. } | Action::DiscardPotion { .. })) {
                    regions.push(Region::new(RegionKind::Potions, potion_entries(g, legal)));
                }
                ScreenKind::Choice(kind)
            }
            Context::RunOver { victory } | Context::CombatOver { victory } => ScreenKind::Over { victory },
            Context::GameOver => ScreenKind::Over { victory: false },
        };
        // Anything legal that no entry offers still gets a (plain) entry, so the UI can never
        // hide an action the engine allows.
        let mut covered = Vec::new();
        for r in &regions {
            for e in &r.entries {
                e.act.collect(&mut covered);
            }
        }
        let extra: Vec<Entry> =
            legal.iter().filter(|a| !covered.contains(a)).map(|a| Entry { thing: Thing::Button(format!("{a:?}")), act: Act::Do(*a), picked: false }).collect();
        regions.push(Region::new(RegionKind::Other, extra));
        regions.retain(|r| !r.entries.is_empty());
        Screen { kind, regions }
    }

    pub fn region(&self, kind: RegionKind) -> Option<(usize, &Region)> {
        self.regions.iter().enumerate().find(|(_, r)| r.kind == kind)
    }

    /// Every action some entry offers.
    pub fn actions(&self) -> Vec<Action> {
        let mut out = Vec::new();
        for r in &self.regions {
            for e in &r.entries {
                e.act.collect(&mut out);
            }
        }
        out
    }
}
