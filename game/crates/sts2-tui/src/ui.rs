//! UI state and input handling. Keys never touch the simulator: they move the focus,
//! open inspectors, or return one [`Action`] taken from the current [`Screen`].

use std::collections::VecDeque;

use sts2::core::view;
use sts2::*;

use crate::fmt::Seg;
use crate::model::{Act, Entry, RegionKind, Screen, ScreenKind, Thing};

/// A key press, independent of the terminal library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Tab,
    BackTab,
    PageUp,
    PageDown,
    Home,
    End,
    Char(char),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Mode {
    #[default]
    Normal,
    /// The focused entry's menu is open.
    Menu { cursor: usize },
    /// Choosing a target for the focused entry (or for item `menu` of its menu).
    Target { menu: Option<usize>, cursor: usize },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PopupKind {
    Deck,
    Relics,
    Potions,
    Map,
    Pile(PileType),
    Detail(Thing),
    Help,
    Log,
    ConfirmQuit,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Popup {
    pub kind: PopupKind,
    /// Highlighted row of a list popup, or the scroll offset of a text popup.
    pub cursor: usize,
}

/// Focus and overlay state (everything the keys can change).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Nav {
    pub screen: Option<ScreenKind>,
    pub region: usize,
    /// Cursor per region of the current screen.
    pub cursors: Vec<usize>,
    pub mode: Mode,
    pub popups: Vec<Popup>,
}

/// Something the key handler asks the application (not the simulator) to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Quit,
    Save,
    Load,
}

#[derive(Default)]
pub struct Effects {
    pub message: Option<String>,
    pub request: Option<Request>,
}

pub const MAX_SCROLL: usize = 400;
const LOG_CAP: usize = 500;

impl Nav {
    /// Adapts the focus to a (possibly different) screen after the game advanced.
    pub fn reconcile(&mut self, screen: &Screen) {
        if self.screen != Some(screen.kind) {
            self.screen = Some(screen.kind);
            self.region = 0;
            self.cursors.clear();
        }
        let fresh = self.cursors.is_empty();
        self.cursors.resize(screen.regions.len(), 0);
        if fresh {
            // A board starts with the cursor in its middle.
            for (c, r) in self.cursors.iter_mut().zip(&screen.regions) {
                if r.cols > 0 {
                    *c = r.entries.len() / 2;
                }
            }
        }
        for (c, r) in self.cursors.iter_mut().zip(&screen.regions) {
            *c = (*c).min(r.entries.len().saturating_sub(1));
        }
        self.region = self.region.min(screen.regions.len().saturating_sub(1));
        self.mode = Mode::Normal;
        self.popups.retain(|p| !matches!(p.kind, PopupKind::Detail(_) | PopupKind::Pile(_)));
    }

    pub fn cursor(&self) -> usize {
        self.cursors.get(self.region).copied().unwrap_or(0)
    }

    /// The focused entry.
    pub fn entry<'a>(&self, screen: &'a Screen) -> Option<&'a Entry> {
        screen.regions.get(self.region)?.entries.get(self.cursor())
    }

    /// The candidate actions while in target mode.
    pub fn targets<'a>(&self, screen: &'a Screen) -> &'a [Action] {
        let Mode::Target { menu, .. } = &self.mode else { return &[] };
        let Some(e) = self.entry(screen) else { return &[] };
        let act = match (menu, &e.act) {
            (Some(i), Act::Menu(items)) => items.get(*i).map(|(_, a)| a),
            (None, a) => Some(a),
            _ => None,
        };
        match act {
            Some(Act::Target(v)) => v,
            _ => &[],
        }
    }

    /// The creature currently aimed at in target mode.
    pub fn aimed(&self, screen: &Screen) -> Option<CreatureId> {
        let Mode::Target { cursor, .. } = &self.mode else { return None };
        match self.targets(screen).get(*cursor)? {
            Action::PlayCard { target, .. } | Action::UsePotion { target, .. } => *target,
            _ => None,
        }
    }
}

/// The rows of a list popup.
pub fn popup_things(sim: &Sim, kind: &PopupKind) -> Vec<Thing> {
    let g = &sim.g;
    match kind {
        PopupKind::Deck => g.players[0].deck.iter().map(|c| Thing::Card(*c)).collect(),
        PopupKind::Relics => g.players[0].relics.iter().map(|r| Thing::Relic(r.id)).collect(),
        PopupKind::Potions => g.players[0].potions.iter().flatten().map(|p| Thing::Potion(p.id)).collect(),
        PopupKind::Pile(p) => match (g.combat.as_deref(), p) {
            (Some(_), PileType::Draw) => view::sorted_draw_pile(g, PlayerId::P0).into_iter().map(Thing::Card).collect(),
            (Some(c), PileType::Discard) => c.pcs[0].discard.iter().map(|c| Thing::Card(*c)).collect(),
            (Some(c), PileType::Exhaust) => c.pcs[0].exhaust.iter().map(|c| Thing::Card(*c)).collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn is_list(kind: &PopupKind) -> bool {
    matches!(kind, PopupKind::Deck | PopupKind::Relics | PopupKind::Potions | PopupKind::Pile(_))
}

fn horizontal(kind: RegionKind) -> bool {
    matches!(kind, RegionKind::Hand | RegionKind::Buttons | RegionKind::MapNodes | RegionKind::Potions)
}

fn normalize(key: Key) -> Key {
    match key {
        Key::Char('h') => Key::Left,
        Key::Char('j') => Key::Down,
        Key::Char('k') => Key::Up,
        Key::Char('l') => Key::Right,
        Key::Char(' ') => Key::Enter,
        k => k,
    }
}

fn digit(key: Key) -> Option<usize> {
    match key {
        Key::Char(c @ '1'..='9') => Some(c as usize - '1' as usize),
        Key::Char('0') => Some(9),
        _ => None,
    }
}

fn step(cur: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    (cur as isize + delta).rem_euclid(len as isize) as usize
}

fn find_do(screen: &Screen, want: Action) -> Option<Action> {
    screen.regions.iter().flat_map(|r| &r.entries).find_map(|e| match &e.act {
        Act::Do(a) if *a == want => Some(*a),
        _ => None,
    })
}

fn popup_key(sim: &Sim, nav: &mut Nav, key: Key, fx: &mut Effects) {
    let Some(top) = nav.popups.last_mut() else { return };
    let toggle = match (&top.kind, key) {
        (PopupKind::Deck, Key::Char('d')) | (PopupKind::Relics, Key::Char('r')) | (PopupKind::Potions, Key::Char('p')) => true,
        (PopupKind::Map, Key::Char('m')) | (PopupKind::Help, Key::Char('?')) | (PopupKind::Log, Key::Char('o')) => true,
        (PopupKind::Pile(PileType::Draw), Key::Char('w')) | (PopupKind::Pile(PileType::Discard), Key::Char('g')) | (PopupKind::Pile(PileType::Exhaust), Key::Char('x')) => true,
        (PopupKind::Detail(_), Key::Char('i')) => true,
        _ => false,
    };
    if let PopupKind::ConfirmQuit = top.kind {
        if matches!(key, Key::Char('y') | Key::Char('q') | Key::Enter) {
            fx.request = Some(Request::Quit);
        }
        nav.popups.pop();
        return;
    }
    if toggle || matches!(key, Key::Esc | Key::Char('q')) {
        nav.popups.pop();
        return;
    }
    let list = is_list(&top.kind);
    let len = if list { popup_things(sim, &top.kind).len() } else { MAX_SCROLL + 1 };
    let max = len.saturating_sub(1);
    match key {
        Key::Up => top.cursor = top.cursor.saturating_sub(1),
        Key::Down => top.cursor = (top.cursor + 1).min(max),
        Key::PageUp | Key::Left => top.cursor = top.cursor.saturating_sub(10),
        Key::PageDown | Key::Right => top.cursor = (top.cursor + 10).min(max),
        Key::Home => top.cursor = 0,
        Key::End => top.cursor = if list { max } else { MAX_SCROLL },
        Key::Enter | Key::Char('i') if list => {
            if let Some(t) = popup_things(sim, &top.kind).get(top.cursor).cloned() {
                nav.popups.push(Popup { kind: PopupKind::Detail(t), cursor: 0 });
            }
        }
        Key::Enter => {
            nav.popups.pop();
        }
        _ => {}
    }
}

fn open(nav: &mut Nav, kind: PopupKind) {
    // The map popup scrolls both ways from where the player is.
    let cursor = if kind == PopupKind::Map { MAX_SCROLL / 2 } else { 0 };
    nav.popups.push(Popup { kind, cursor });
}

/// Why the focused entry cannot be acted on, when that is worth a message rather than a popup.
fn why_not(sim: &Sim, e: &Entry) -> Option<String> {
    use sts2::core::card::{unplayable_reason, Unplayable};
    use sts2::core::exec::ChoiceItem;
    let plain = |table: &str, key: &str| crate::fmt::format_plain(crate::loc::raw(table, key), &crate::fmt::Vars::new()).replace('\n', " ");
    let g = &sim.g;
    match &e.thing {
        Thing::Card(c) => {
            if sim.pending_choice().is_some() {
                return Some(if e.picked { "Already picked.".to_string() } else { "Not available.".to_string() });
            }
            if !g.in_combat() || c.idx() >= g.cards.len() || g.card(*c).pile != PileType::Hand {
                return None;
            }
            let r = unplayable_reason(g, *c);
            let key = if r.contains(Unplayable::ENERGY_COST_TOO_HIGH) {
                "NOT_ENOUGH_ENERGY"
            } else if r.contains(Unplayable::STAR_COST_TOO_HIGH) {
                "NOT_ENOUGH_STARS"
            } else if r.contains(Unplayable::NO_LIVING_ALLIES) {
                "NO_LIVING_ALLIES"
            } else {
                "UNPLAYABLE"
            };
            Some(plain("combat_messages", key))
        }
        Thing::Item(i) => match sim.pending_choice().and_then(|(req, _)| req.items.get(*i)) {
            Some(ChoiceItem::ShopEntry { affordable: false, .. }) => Some(plain("merchant_room", "MERCHANT.talk.purchaseFailureGold.line1")),
            Some(ChoiceItem::EventOption { locked: true, .. }) => Some("This option is locked.".to_string()),
            _ => Some(if e.picked { "Already picked.".to_string() } else { "Not available.".to_string() }),
        },
        Thing::Cell { .. } => Some("Already uncovered.".to_string()),
        Thing::Bundle(_) | Thing::Button(_) => Some("Not available.".to_string()),
        _ => None,
    }
}

/// Activates the focused entry (or item `menu` of its menu).
fn activate(sim: &Sim, screen: &Screen, nav: &mut Nav, fx: &mut Effects) -> Option<Action> {
    let e = nav.entry(screen)?;
    match &e.act {
        Act::Do(a) => Some(*a),
        Act::Target(_) => {
            nav.mode = Mode::Target { menu: None, cursor: 0 };
            None
        }
        Act::Menu(_) => {
            nav.mode = Mode::Menu { cursor: 0 };
            None
        }
        Act::None => {
            match why_not(sim, e) {
                Some(m) => fx.message = Some(m),
                None => open(nav, PopupKind::Detail(e.thing.clone())),
            }
            None
        }
    }
}

/// Handles one key. Returns the action to apply to the simulator, if the key chose one;
/// the action always comes from `screen`, which is built from the legal actions.
pub fn nav_key(sim: &Sim, screen: &Screen, nav: &mut Nav, key: Key, fx: &mut Effects) -> Option<Action> {
    let key = normalize(key);
    if !nav.popups.is_empty() {
        popup_key(sim, nav, key, fx);
        return None;
    }
    match nav.mode.clone() {
        Mode::Target { menu, cursor } => {
            let targets = nav.targets(screen);
            if targets.is_empty() {
                nav.mode = Mode::Normal;
                return None;
            }
            let n = targets.len();
            if let Some(d) = digit(key) {
                return targets.get(d).copied().inspect(|_| nav.mode = Mode::Normal);
            }
            match key {
                Key::Left | Key::Up | Key::BackTab => nav.mode = Mode::Target { menu, cursor: step(cursor, n, -1) },
                Key::Right | Key::Down | Key::Tab => nav.mode = Mode::Target { menu, cursor: step(cursor, n, 1) },
                Key::Enter => {
                    let a = targets.get(cursor).copied();
                    nav.mode = Mode::Normal;
                    return a;
                }
                Key::Esc => nav.mode = if let Some(m) = menu { Mode::Menu { cursor: m } } else { Mode::Normal },
                Key::Char('i') => {
                    if let Some(t) = nav.aimed(screen) {
                        open(nav, PopupKind::Detail(Thing::Creature(t)));
                    }
                }
                Key::Char('?') => open(nav, PopupKind::Help),
                _ => {}
            }
            return None;
        }
        Mode::Menu { cursor } => {
            let items = match nav.entry(screen).map(|e| &e.act) {
                Some(Act::Menu(items)) => items,
                _ => {
                    nav.mode = Mode::Normal;
                    return None;
                }
            };
            let n = items.len();
            let pick = |nav: &mut Nav, i: usize| -> Option<Action> {
                match items.get(i).map(|(_, a)| a) {
                    Some(Act::Do(a)) => {
                        nav.mode = Mode::Normal;
                        Some(*a)
                    }
                    Some(Act::Target(_)) => {
                        nav.mode = Mode::Target { menu: Some(i), cursor: 0 };
                        None
                    }
                    _ => None,
                }
            };
            if let Some(d) = digit(key) {
                return pick(nav, d);
            }
            match key {
                Key::Up | Key::Left | Key::BackTab => nav.mode = Mode::Menu { cursor: step(cursor, n, -1) },
                Key::Down | Key::Right | Key::Tab => nav.mode = Mode::Menu { cursor: step(cursor, n, 1) },
                Key::Enter => return pick(nav, cursor),
                Key::Esc => nav.mode = Mode::Normal,
                Key::Char('i') => {
                    if let Some(e) = nav.entry(screen) {
                        open(nav, PopupKind::Detail(e.thing.clone()));
                    }
                }
                Key::Char('?') => open(nav, PopupKind::Help),
                _ => {}
            }
            return None;
        }
        Mode::Normal => {}
    }

    let in_combat = sim.g.combat.is_some();
    if let Some(d) = digit(key) {
        // Number keys pick from the primary region (a board has too many cells for that).
        if screen.regions.first().is_some_and(|r| d < r.entries.len() && r.cols == 0) {
            nav.region = 0;
            if let Some(c) = nav.cursors.get_mut(0) {
                *c = d;
            }
            return activate(sim, screen, nav, fx);
        }
        return None;
    }
    let nregions = screen.regions.len();
    let region_kind = screen.regions.get(nav.region).map(|r| r.kind);
    let len = screen.regions.get(nav.region).map_or(0, |r| r.entries.len());
    let move_cursor = |nav: &mut Nav, delta: isize| {
        let r = nav.region;
        if let Some(c) = nav.cursors.get_mut(r) {
            *c = step(*c, len, delta);
        }
    };
    let move_region = |nav: &mut Nav, delta: isize| {
        if nregions > 0 {
            nav.region = step(nav.region, nregions, delta);
        }
    };
    let horiz = region_kind.is_some_and(horizontal);
    let cols = screen.regions.get(nav.region).map_or(0, |r| r.cols);
    // On a board the arrows move in two dimensions and stop at the edges.
    let move_grid = |nav: &mut Nav, dx: isize, dy: isize| {
        let r = nav.region;
        if let Some(c) = nav.cursors.get_mut(r) {
            let (x, y) = ((*c % cols) as isize + dx, (*c / cols) as isize + dy);
            let rows = len.div_ceil(cols) as isize;
            if x >= 0 && x < cols as isize && y >= 0 && y < rows && ((y * cols as isize + x) as usize) < len {
                *c = (y * cols as isize + x) as usize;
            }
        }
    };
    match key {
        Key::Tab => move_region(nav, 1),
        Key::BackTab => move_region(nav, -1),
        Key::Left if cols > 0 => move_grid(nav, -1, 0),
        Key::Right if cols > 0 => move_grid(nav, 1, 0),
        Key::Up if cols > 0 => move_grid(nav, 0, -1),
        Key::Down if cols > 0 => move_grid(nav, 0, 1),
        Key::Left if horiz => move_cursor(nav, -1),
        Key::Right if horiz => move_cursor(nav, 1),
        Key::Up if !horiz => move_cursor(nav, -1),
        Key::Down if !horiz => move_cursor(nav, 1),
        Key::Left | Key::Up => move_region(nav, -1),
        Key::Right | Key::Down => move_region(nav, 1),
        Key::Home => {
            let r = nav.region;
            if let Some(c) = nav.cursors.get_mut(r) {
                *c = 0;
            }
        }
        Key::End => {
            let r = nav.region;
            if let Some(c) = nav.cursors.get_mut(r) {
                *c = len.saturating_sub(1);
            }
        }
        Key::Enter => return activate(sim, screen, nav, fx),
        Key::Char('e') => return find_do(screen, Action::EndTurn),
        Key::Char('c') => return find_do(screen, Action::Confirm),
        Key::Char('n') => return find_do(screen, Action::Skip),
        // The board's tool switch (the first button of a grid screen).
        Key::Char('t') if screen.region(RegionKind::Grid).is_some() => {
            return screen.region(RegionKind::Buttons).and_then(|(_, r)| r.entries.first()).and_then(|e| match &e.act {
                Act::Do(a) => Some(*a),
                _ => None,
            });
        }
        Key::Char('i') => {
            if let Some(e) = nav.entry(screen) {
                open(nav, PopupKind::Detail(e.thing.clone()));
            }
        }
        Key::Char('d') => open(nav, PopupKind::Deck),
        Key::Char('r') => open(nav, PopupKind::Relics),
        Key::Char('p') => match screen.region(RegionKind::Potions) {
            Some((i, _)) => nav.region = i,
            None => open(nav, PopupKind::Potions),
        },
        Key::Char('m') if sim.g.run.as_deref().is_some_and(|r| r.map.is_some()) => open(nav, PopupKind::Map),
        Key::Char('w') if in_combat => open(nav, PopupKind::Pile(PileType::Draw)),
        Key::Char('g') if in_combat => open(nav, PopupKind::Pile(PileType::Discard)),
        Key::Char('x') if in_combat => open(nav, PopupKind::Pile(PileType::Exhaust)),
        Key::Char('o') => open(nav, PopupKind::Log),
        Key::Char('?') => open(nav, PopupKind::Help),
        Key::Char('S') => fx.request = Some(Request::Save),
        Key::Char('L') => fx.request = Some(Request::Load),
        Key::Char('q') => open(nav, PopupKind::ConfirmQuit),
        _ => {}
    }
    None
}

/// Everything rendering needs besides the simulator.
pub struct UiState {
    pub nav: Nav,
    /// `Sim::legal_actions()` as of the last [`UiState::sync`].
    pub legal: Vec<Action>,
    pub screen: Screen,
    pub log: VecDeque<Vec<Seg>>,
    /// Creature names for the log (creatures may be gone when their events are read).
    pub names: crate::text::Names,
    /// Status line message (cleared by the next key).
    pub message: Option<String>,
    pub request: Option<Request>,
    /// Shown in the top bar when the random agent is playing.
    pub agent: bool,
    /// The closing event page already copied into the log (event and page key).
    closing_logged: Option<(EventId, String)>,
}

impl UiState {
    pub fn new(sim: &mut Sim) -> UiState {
        let mut ui = UiState {
            nav: Nav::default(),
            legal: Vec::new(),
            screen: Screen { kind: ScreenKind::Over { victory: false }, regions: Vec::new() },
            log: VecDeque::new(),
            names: Default::default(),
            message: None,
            request: None,
            agent: false,
            closing_logged: None,
        };
        ui.sync(sim);
        ui
    }

    /// Refreshes the cached legal actions, screen model and combat log after the game advanced.
    pub fn sync(&mut self, sim: &mut Sim) {
        self.legal = sim.legal_actions().to_vec();
        for ev in sim.drain_events() {
            if let Some(line) = crate::text::log_line(&sim.g, &mut self.names, &ev) {
                self.push_log(line);
            }
        }
        // An event's closing description goes into the log once, in full.
        let closing = sts2::core::run::event::closing_page(&sim.g).map(|(id, key)| (id, key.to_string()));
        if closing != self.closing_logged {
            if let Some((title, segs)) = crate::text::event_closing(&sim.g) {
                let mut line: Vec<Seg> = vec![(format!("{title}: "), ratatui::style::Style::default().fg(ratatui::style::Color::Yellow))];
                line.extend(segs.into_iter().map(|(t, st)| (t.replace('\n', " "), st)));
                self.push_log(line);
            }
            self.closing_logged = closing;
        }
        self.names.observe(&sim.g);
        self.screen = Screen::build(sim, &self.legal);
        self.nav.reconcile(&self.screen);
    }

    fn push_log(&mut self, line: Vec<Seg>) {
        if self.log.len() >= LOG_CAP {
            self.log.pop_front();
        }
        self.log.push_back(line);
    }

    /// Handles a key press; returns the simulator action it chose, if any.
    pub fn handle_key(&mut self, sim: &Sim, key: Key) -> Option<Action> {
        let mut fx = Effects::default();
        let a = nav_key(sim, &self.screen, &mut self.nav, key, &mut fx);
        self.message = fx.message;
        if fx.request.is_some() {
            self.request = fx.request;
        }
        a
    }
}
