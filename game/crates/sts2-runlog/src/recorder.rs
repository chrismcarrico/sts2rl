//! Turns a run into a [`RunDoc`] by looking at the game before and after every step.
//!
//! Call [`Recorder::before`] with the action about to be taken, step the sim, then call
//! [`Recorder::after`]. Before the step the recorder notes what the step is (a fight action with
//! the board as it stands, a decision with its options, or something else) and the legal
//! actions. After it, it drains the engine's event log (delivered exactly once per step, so the
//! sim needs `log_enabled`) and files the step's events with it, then notices floors, maps and
//! fights starting and ending.
//!
//! Filing rules:
//! - A decision or step goes to the floor it began on (the "proceed" that leaves a boss's rewards
//!   for the next act stays with the boss), except a map choice, which goes to the floor it led
//!   to: it is that floor's first item.
//! - The step that starts a fight keeps the events before `combat_start`; the rest open the
//!   fight's `start_events`.
//! - A fight is filed on its floor when it ends, after the decision that started it (an event's
//!   "fight" option) and before its rewards.
//! - A multi-pick selection (several `select`s then `confirm`) is one decision with several steps.

use std::collections::{BTreeMap, HashMap, HashSet};

use sts2::core::exec::{Cause, LogMeta};
use sts2::core::view::run_summary;
use sts2::*;
use sts2_tui::text;

use crate::codes::encode;
use crate::names::id;
use crate::schema::*;
use crate::schema::Combat;
use crate::snapshot::{self as snap};

fn live(g: &Game) -> bool {
    g.combat.as_deref().is_some_and(|c| c.in_progress && !c.ended)
}

fn room_name(g: &Game) -> String {
    match g.run.as_deref() {
        Some(r) => id(r.room_type),
        None => g.combat.as_deref().map(|c| id(c.room_type)).unwrap_or_else(|| "Unassigned".into()),
    }
}

fn pile(p: PileType) -> String {
    id(p).to_lowercase()
}

/// What `before` learnt about the step being taken.
enum Pending {
    Combat(CombatAction),
    Decision { req: Option<ChoiceRequest>, action: Action, partial: Vec<u16>, info: StepInfo },
    /// With the floor it began on.
    Step(Step, Option<(i32, i32)>),
}

struct OpenDecision {
    /// `None` for a map choice.
    req: Option<ChoiceRequest>,
    rec: Decision,
    before: Vec<PlayerState>,
    /// The floor it began on (`None` for a map choice: the floor it leads to).
    home: Option<(i32, i32)>,
    /// The floor current when it began.
    home_before: Option<(i32, i32)>,
}

struct OpenCombat {
    rec: Combat,
    seen: HashSet<u16>,
    /// Per seat, the round whose pile contents were last recorded.
    piles_round: Vec<i32>,
    /// How many times each source went off (distinct calls that logged something).
    triggers: HashMap<Source, u32>,
    /// Per seat, the relics as last recorded.
    relics: Vec<Option<Vec<RelicState>>>,
}

/// Records one run; see the module docs.
pub struct Recorder {
    batch_id: String,
    run_id: u64,
    gl: Glossary,
    copies: snap::Copies,
    /// Every player after the previous step.
    prev: Vec<PlayerState>,
    floors: Vec<Floor>,
    floor: Option<Floor>,
    acts: Vec<ActMap>,
    act: Option<ActMap>,
    combat: Option<OpenCombat>,
    combats: u32,
    decision: Option<OpenDecision>,
    /// An event decision filed before its event finished (its last option opened a card
    /// selection, say): the floor it is on, to give it the closing text once there is one.
    closing_wanted: Option<(i32, i32)>,
    /// Co-op map votes that have not travelled yet: they go to the floor the last vote leads to.
    votes: Vec<Item>,
    pending: Option<Pending>,
    actions: Vec<(u8, String)>,
    /// Per seat over the run: damage dealt, damage taken, cards played.
    totals: Vec<(i64, i64, u32)>,
    /// Per seat over the run's fights: what each source did.
    run_sources: Vec<BTreeMap<(String, String), SourceStat>>,
    /// Fights filed, for the summary: (won, lost, floor, room, encounter).
    results: Vec<(bool, bool, i32, String, Option<String>)>,
}

impl Recorder {
    /// Turns the sim's event log on (the recorder drains it every step).
    pub fn new(batch_id: &str, run_id: u64, sim: &mut Sim) -> Recorder {
        sim.log_enabled = true;
        sim.drain_events();
        let mut gl = Glossary::default();
        for p in &sim.g.players {
            gl.character(p.character);
        }
        let mut copies = snap::Copies::default();
        let prev = snap::player_states(&sim.g, &mut gl, &mut copies);
        let n = sim.g.players.len();
        let mut r = Recorder {
            batch_id: batch_id.to_string(),
            run_id,
            gl,
            copies,
            prev,
            floors: Vec::new(),
            floor: None,
            acts: Vec::new(),
            act: None,
            combat: None,
            combats: 0,
            decision: None,
            closing_wanted: None,
            votes: Vec::new(),
            pending: None,
            actions: Vec::new(),
            totals: vec![(0, 0, 0); n],
            run_sources: vec![BTreeMap::new(); n],
            results: Vec::new(),
        };
        r.after(sim);
        r
    }

    /// Call just before `sim.step_as(who, a)`; `legal` is `who`'s legal actions.
    pub fn before(&mut self, sim: &Sim, who: PlayerId, legal: &[Action], a: &Action, step: u64) {
        self.before_with(sim, who, legal, a, step, None)
    }

    /// [`Recorder::before`] with what the policy thought of the step.
    pub fn before_with(&mut self, sim: &Sim, who: PlayerId, legal: &[Action], a: &Action, step: u64, policy: Option<PolicyOutput>) {
        let g = &sim.g;
        let code = encode(a);
        let info = StepInfo { step, legal: legal.iter().map(encode).collect(), taken: legal.iter().position(|x| x == a).unwrap_or(u16::MAX as usize) as u16, policy };
        self.actions.push((who.0, code.clone()));
        let k = who.idx();

        let pending = if live(g) && !matches!(a, Action::Travel { .. }) {
            // Every player's legal actions, for which of their hand cards are playable.
            let all: Vec<Vec<Action>> = (0..g.players.len()).map(|p| if p == k { legal.to_vec() } else { sim.list_legal_actions_for(PlayerId(p as u8)) }).collect();
            let round = g.combat().round;
            let mut no_relics = vec![None; g.players.len()];
            let (piles, relics): (Vec<bool>, &mut [Option<Vec<RelicState>>]) = match self.combat.as_mut() {
                Some(oc) => (oc.piles_round.iter_mut().map(|r| std::mem::replace(r, round) != round).collect(), &mut oc.relics),
                None => (vec![true; g.players.len()], &mut no_relics),
            };
            let state = snap::combat_state(g, &mut self.gl, &self.copies, &all, &piles, relics);
            let pc = &g.combat().pcs[k];
            let mut ca = CombatAction { player: who.0, round: g.combat().round, kind: String::new(), card: None, uid: None, copy: None, potion: None, target: None, choice: None, info, state, events: Vec::new() };
            let potion = |slot: u8, gl: &mut Glossary| g.players[k].potions.get(slot as usize).and_then(|x| x.as_ref()).map(|x| gl.potion(g, x.id));
            match *a {
                Action::PlayCard { hand, target } => {
                    ca.kind = "play".into();
                    if let Some(&uid) = pc.hand.get(hand as usize) {
                        ca.card = Some(self.gl.card(g, uid));
                        ca.uid = Some(uid.0);
                        ca.copy = self.copies.of_combat_card(g, uid);
                    }
                    ca.target = target.map(|t| t.0);
                }
                Action::UsePotion { slot, target } => {
                    ca.kind = "potion".into();
                    ca.potion = potion(slot, &mut self.gl);
                    ca.target = target.map(|t| t.0);
                }
                Action::DiscardPotion { slot } => {
                    ca.kind = "discard_potion".into();
                    ca.potion = potion(slot, &mut self.gl);
                }
                Action::EndTurn => ca.kind = "end_turn".into(),
                _ => {
                    ca.kind = code.split(':').next().unwrap_or("").to_string();
                    if let Some((req, partial)) = sim.pending_choice() {
                        let options = snap::options(g, &mut self.gl, req).into_iter().map(|o| o.label).collect();
                        ca.choice = Some(ChoiceCtx { kind: id(req.kind), title: snap::title(g, req), prompt: snap::prompt(g, req), options, min: req.min, max: req.max, picked: partial.to_vec() });
                    }
                }
            }
            Pending::Combat(ca)
        } else if matches!(a, Action::Travel { .. }) {
            Pending::Decision { req: None, action: *a, partial: Vec::new(), info }
        } else if let Some((req, partial)) = sim.pending_choice().filter(|_| matches!(a, Action::Select { .. } | Action::Deselect { .. } | Action::Confirm | Action::Skip)) {
            Pending::Decision { req: Some(req.clone()), action: *a, partial: partial.to_vec(), info }
        } else {
            let label = match *a {
                Action::UsePotion { slot, .. } | Action::DiscardPotion { slot } => {
                    let name = g.players[k].potions.get(slot as usize).and_then(|x| x.as_ref()).map(|x| text::potion_name(x.id)).unwrap_or_else(|| "?".into());
                    format!("{} {name}", if matches!(a, Action::UsePotion { .. }) { "Use" } else { "Discard" })
                }
                _ => code.clone(),
            };
            Pending::Step(Step { player: who.0, label, info, events: Vec::new() }, self.floor_key())
        };

        // Open the decision record now, while the options are on screen.
        if let Pending::Decision { req, info, .. } = &pending {
            let same = self.decision.as_ref().is_some_and(|d| d.req.is_some() && d.req == *req);
            if !same {
                if let Some(d) = self.decision.take() {
                    // A different choice replaced it without it being answered; file it as it is.
                    self.file_decision(d, true);
                }
                let cr = &g.creatures[k];
                let p = &g.players[k];
                let rec = match req {
                    Some(req) => Decision {
                        kind: id(req.kind),
                        player: who.0,
                        title: snap::title(g, req),
                        prompt: snap::prompt(g, req),
                        source: snap::source(g, req),
                        page: snap::event_page(g, req),
                        closing: None,
                        hp: cr.hp,
                        max_hp: cr.max_hp,
                        gold: p.gold,
                        options: snap::options(g, &mut self.gl, req),
                        min: req.min,
                        max: req.max,
                        can_skip: req.can_skip,
                        picked: Vec::new(),
                        skipped: false,
                        unfinished: false,
                        changes: Vec::new(),
                        steps: Vec::new(),
                        events: Vec::new(),
                    },
                    None => {
                        let opts = snap::travel_options(g, legal);
                        let picked = opts.iter().position(|(x, _)| x == a).map(|i| vec![i as u16]).unwrap_or_default();
                        Decision {
                            kind: "Map".into(),
                            player: who.0,
                            title: "Map".into(),
                            prompt: None,
                            source: None,
                            page: None,
                            closing: None,
                            hp: cr.hp,
                            max_hp: cr.max_hp,
                            gold: p.gold,
                            options: opts.into_iter().map(|(_, o)| o).collect(),
                            min: 1,
                            max: 1,
                            can_skip: false,
                            picked,
                            skipped: false,
                            unfinished: false,
                            changes: Vec::new(),
                            steps: Vec::new(),
                            events: Vec::new(),
                        }
                    }
                };
                let home = if req.is_some() { self.floor_key() } else { None };
                self.decision = Some(OpenDecision { req: req.clone(), rec, before: self.prev.clone(), home, home_before: self.floor_key() });
            }
            if let Some(d) = self.decision.as_mut() {
                d.rec.steps.push(info.clone());
            }
        }
        self.pending = Some(pending);
    }

    /// Call right after the step.
    pub fn after(&mut self, sim: &mut Sim) {
        let raw = sim.drain_log();
        self.after_log(sim, raw);
    }

    /// [`Recorder::after`] with the step's log drained by the caller (which may need the events
    /// too, as the Python binding does for reward functions).
    pub fn after_log(&mut self, sim: &Sim, raw: Vec<(LogEvent, LogMeta)>) {
        let g = &sim.g;
        let mut events: Vec<Event> = Vec::with_capacity(raw.len());
        // The call number of each event's source (0: none), for counting triggers.
        let mut calls: Vec<u32> = Vec::with_capacity(raw.len());
        for (e, meta) in &raw {
            let ev = self.event(g, e);
            let by = meta.cause.map(|c| self.source(g, c));
            let mods = meta.modifiers.iter().map(|&c| self.source(g, c)).collect();
            // A draw is logged as a move from the draw pile to the hand and then a draw.
            if let (Ev::Draw { card }, Some(Event { ev: Ev::Move { card: moved, from, to }, .. })) = (&ev, events.last()) {
                if moved == card && from == "draw" && to == "hand" {
                    events.pop();
                    calls.pop();
                }
            }
            calls.push(if by.is_some() { meta.call } else { 0 });
            events.push(Event { ev, by, mods });
        }
        self.track_map(g);
        let now = snap::player_states(g, &mut self.gl, &mut self.copies);
        self.track_floor(g);

        // A fight starting in this step takes the events from `combat_start` on.
        let started = self.combat.is_none() && live(g);
        let (start_events, start_calls) = match events.iter().position(|e| matches!(e.ev, Ev::CombatStart)).filter(|_| started) {
            Some(i) => (events.split_off(i), calls.split_off(i)),
            None => (Vec::new(), Vec::new()),
        };

        match self.pending.take() {
            Some(Pending::Combat(mut ca)) => {
                ca.events = events;
                match self.combat.as_mut() {
                    Some(c) => {
                        count_triggers(&mut c.triggers, &ca.events, &calls);
                        c.rec.actions.push(ca)
                    }
                    // Not expected: a fight action with no fight open.
                    None => self.push_item(None, Item::Step(Step { player: ca.player, label: ca.kind.clone(), info: ca.info, events: ca.events })),
                }
            }
            Some(Pending::Decision { req, action, partial, .. }) => {
                if let Some(d) = self.decision.as_mut() {
                    d.rec.events.extend(events);
                }
                let done = match (&req, action) {
                    (None, _) => true,
                    (Some(_), Action::Deselect { .. }) => false,
                    (Some(r), Action::Select { idx }) => {
                        let mut picks = partial.clone();
                        picks.push(idx);
                        // Still open with this pick added: a multi-pick in progress.
                        let open = sim.pending_choice().is_some_and(|(now, part)| now == r && part == picks.as_slice());
                        if !open {
                            if let Some(d) = self.decision.as_mut() {
                                d.rec.picked = picks;
                            }
                        }
                        !open
                    }
                    (Some(_), _) => {
                        if let Some(d) = self.decision.as_mut() {
                            d.rec.picked = partial.clone();
                            d.rec.skipped = matches!(action, Action::Skip) && partial.is_empty();
                        }
                        true
                    }
                };
                if done {
                    if let Some(mut d) = self.decision.take() {
                        d.rec.changes = snap::all_changes(&d.before, &now);
                        if d.rec.kind == "Event" {
                            d.rec.closing = snap::event_closing(g);
                            self.closing_wanted = if d.rec.closing.is_none() { d.home } else { None };
                        }
                        self.file_decision(d, false);
                    }
                }
            }
            Some(Pending::Step(mut s, home)) => {
                s.events = events;
                self.push_item(home, Item::Step(s));
            }
            None => {}
        }

        self.find_closing(g);
        if started {
            self.open_combat(g, start_events);
            if let Some(c) = self.combat.as_mut() {
                count_triggers(&mut c.triggers, &c.rec.start_events, &start_calls);
            }
        }
        if let Some(c) = self.combat.as_mut() {
            if live(g) {
                note_creatures(g, &mut self.gl, c);
            } else {
                self.close_combat(g);
            }
        }
        self.prev = now;
    }

    /// Gives the waiting event decision its closing text once the event has one.
    fn find_closing(&mut self, g: &Game) {
        let Some(home) = self.closing_wanted else { return };
        if self.floor_key() != Some(home) {
            self.closing_wanted = None;
            return;
        }
        let Some(text) = snap::event_closing(g) else { return };
        self.closing_wanted = None;
        let last = self.floor.as_mut().and_then(|f| f.items.iter_mut().rev().find_map(|it| match it {
            Item::Decision(d) if d.kind == "Event" => Some(d),
            _ => None,
        }));
        if let Some(d) = last {
            d.closing = Some(text);
        }
    }

    fn file_decision(&mut self, mut d: OpenDecision, unfinished: bool) {
        d.rec.unfinished = unfinished;
        // A map vote that did not travel (co-op: the others have not voted yet) waits for the floor.
        if d.req.is_none() && !unfinished && self.floor_key() == d.home_before {
            self.votes.push(Item::Decision(d.rec));
            return;
        }
        self.push_item(d.home, Item::Decision(d.rec));
    }

    fn floor_key(&self) -> Option<(i32, i32)> {
        self.floor.as_ref().map(|f| (f.floor, f.act))
    }

    /// Files `item` on floor `home` (`None`: the current floor).
    fn push_item(&mut self, home: Option<(i32, i32)>, item: Item) {
        let last_step = match &item {
            Item::Decision(d) => d.steps.last().map(|s| s.step),
            Item::Step(s) => Some(s.info.step),
            Item::Combat(c) => c.actions.last().map(|a| a.info.step),
        };
        let current = self.floor.as_mut().filter(|f| home.is_none_or(|h| (f.floor, f.act) == h));
        let target = match current {
            Some(f) => Some(f),
            None => self.floors.iter_mut().rev().find(|f| home == Some((f.floor, f.act))),
        };
        let target = match target {
            Some(f) => Some(f),
            None => self.floor.as_mut(),
        };
        if let Some(f) = target {
            if let Some(s) = last_step {
                f.steps[1] = f.steps[1].max(s);
            }
            f.items.push(item);
        }
    }

    /// A cause, named for the document.
    fn source(&mut self, g: &Game, c: Cause) -> Source {
        let gl = &mut self.gl;
        let card_owner = |card: CardUid| (card.idx() < g.cards.len()).then(|| g.card(card).owner.0);
        let s = |kind: &str, id: String, seat: Option<u8>, cid: Option<u16>| Source { kind: kind.into(), id, seat, cid };
        match c {
            Cause::Card { card, id: cid } => {
                let key = if card.idx() < g.cards.len() && g.card(card).id == cid { gl.card(g, card) } else { id(cid) };
                s("card", key, card_owner(card), None)
            }
            Cause::Relic { owner, id: r } => s("relic", gl.relic(g, r), Some(owner.0), None),
            Cause::Power { owner, id: p, applier } => {
                let seat = applier.and_then(|a| seat_of_creature(g, a)).or_else(|| seat_of_creature(g, owner));
                s("power", gl.power_id(p), seat, Some(owner.0))
            }
            Cause::Potion { owner, id: p } => s("potion", gl.potion(g, p), Some(owner.0), None),
            Cause::Orb { owner, id: o } => s("orb", gl.orb_id(o), Some(owner.0), None),
            Cause::Monster { creature, id: m } => s("monster", gl.monster(m), seat_of_creature(g, creature), Some(creature.0)),
            Cause::Enchantment { card, id: e } => s("enchantment", gl.enchantment(e), card_owner(card), None),
            Cause::Affliction { card, id: a } => s("affliction", gl.affliction(a), card_owner(card), None),
        }
    }

    fn event(&mut self, g: &Game, e: &LogEvent) -> Ev {
        let gl = &mut self.gl;
        let card = |gl: &mut Glossary, c: CardUid| if c.idx() < g.cards.len() { gl.card(g, c) } else { "?".into() };
        match e {
            LogEvent::CardPlayed { card: c, id: cid, target } => {
                let key = if c.idx() < g.cards.len() && g.card(*c).id == *cid { gl.card(g, *c) } else { id(cid) };
                let seat = if c.idx() < g.cards.len() { g.card(*c).owner.0 } else { 0 };
                Ev::Play { card: key, uid: c.0, seat, target: target.map(|t| t.0) }
            }
            LogEvent::CardDrawn { card: c } => Ev::Draw { card: card(gl, *c) },
            LogEvent::CardMoved { card: c, from, to } => Ev::Move { card: card(gl, *c), from: pile(*from), to: pile(*to) },
            LogEvent::Shuffled => Ev::Shuffle,
            LogEvent::Damage { target, blocked, unblocked, killed, dealer } => Ev::Damage { src: dealer.map(|d| d.0), tgt: target.0, blocked: *blocked, unblocked: *unblocked, killed: *killed },
            LogEvent::BlockGained { target, amount } => Ev::Block { tgt: target.0, amount: *amount },
            LogEvent::Healed { target, amount } => Ev::Heal { tgt: target.0, amount: *amount },
            LogEvent::PowerChanged { target, power, amount, total } => Ev::Power { tgt: target.0, id: gl.power_id(*power), amount: *amount, total: *total },
            LogEvent::PowerRemoved { target, power } => Ev::PowerRemoved { tgt: target.0, id: gl.power_id(*power) },
            LogEvent::CreatureDied { creature } => Ev::Died { cid: creature.0 },
            LogEvent::CreatureAdded { creature, monster } => Ev::Spawn { cid: creature.0, monster: monster.map(|m| gl.monster(m)) },
            LogEvent::MonsterMove { creature, monster, move_id, .. } => Ev::MonsterMove { cid: creature.0, monster: gl.monster(*monster), name: text::move_name(*monster, move_id) },
            LogEvent::EnergyChanged { delta } => Ev::Energy { delta: *delta },
            LogEvent::StarsChanged { delta } => Ev::Stars { delta: *delta },
            LogEvent::GoldChanged { delta } => Ev::Gold { delta: *delta },
            LogEvent::TurnStarted { side, round } => Ev::Turn { side: if *side == CombatSide::Player { "player" } else { "enemy" }.into(), round: *round },
            LogEvent::CombatStarted => Ev::CombatStart,
            LogEvent::CombatEnded { victory } => Ev::CombatEnd { victory: *victory },
            LogEvent::PotionUsed { potion } => Ev::Potion { id: gl.potion(g, *potion) },
            LogEvent::RelicObtained { relic } => Ev::Relic { id: gl.relic(g, *relic) },
            LogEvent::Text(s) => Ev::Text { text: s.clone() },
            LogEvent::OrbChanneled { orb } => Ev::Channel { orb: gl.orb_id(*orb) },
            LogEvent::OrbEvoked { orb } => Ev::Evoke { orb: gl.orb_id(*orb) },
            LogEvent::MaxHpChanged { target, delta } => Ev::MaxHp { tgt: target.0, delta: *delta },
        }
    }

    // -------------------------------------------------------------- maps and floors

    /// Snapshots the act map when a new one appears (and when content replaces it).
    fn track_map(&mut self, g: &Game) {
        let act = g.act_index + 1;
        let Some(run) = g.run.as_deref() else { return };
        let Some(m) = run.map.as_ref() else { return };
        let points = || -> Vec<MapPoint> {
            m.points
                .iter()
                .map(|p| {
                    let mut children: Vec<u16> = p.children.iter().copied().collect();
                    children.sort_unstable();
                    MapPoint { col: p.coord.col, row: p.coord.row, ty: id(p.ty), children }
                })
                .collect()
        };
        if let Some(x) = self.act.as_mut().filter(|x| x.act == act) {
            // Some content replaces the act's map (the Golden Compass): keep the path so far.
            let boss = m.p(m.boss).coord;
            if x.points.len() != m.points.len() || x.points.get(x.boss as usize).map(|p| (p.col, p.row)) != Some((boss.col, boss.row)) {
                x.points = points();
                x.boss = m.boss;
                x.start = m.start;
                x.second_boss = m.second_boss;
            }
            return;
        }
        if let Some(old) = self.act.take() {
            self.acts.push(old);
        }
        let act_id = run.acts.get(g.act_index as usize).map(|a| self.gl.act(a.id)).unwrap_or_default();
        self.act = Some(ActMap { act, id: act_id, points: points(), start: m.start, boss: m.boss, second_boss: m.second_boss, path: Vec::new() });
    }

    fn track_floor(&mut self, g: &Game) {
        let (floor, act) = (g.total_floor, g.act_index + 1);
        let step = self.actions.len().saturating_sub(1) as u64;
        if self.floor.as_ref().map(|f| (f.floor, f.act)) != Some((floor, act)) {
            // A new act starts on the floor the boss was on, before its first room is entered.
            let act_start = self.floor.as_ref().is_some_and(|f| f.floor == floor && f.act != act);
            self.close_floor();
            // The point travelled to, if this floor was reached from the map.
            let coord = g.run.as_deref().and_then(|r| r.visited.last()).map(|c| [c.col, c.row]);
            let coord = coord.filter(|c| self.act.as_ref().is_some_and(|m| m.act == act && !m.path.iter().any(|p| [p.col, p.row] == *c)));
            let mut point = None;
            if let (Some(c), Some(m)) = (coord, self.act.as_mut()) {
                m.path.push(PathStep { col: c[0], row: c[1], floor });
                point = m.points.iter().find(|p| p.col == c[0] && p.row == c[1]).map(|p| p.ty.clone());
            }
            self.floor = Some(Floor {
                floor,
                act,
                coord,
                point,
                room: if act_start { "ActStart".into() } else { "Unassigned".into() },
                encounter: None,
                event: None,
                steps: [if self.actions.is_empty() { 0 } else { step }; 2],
                enter: self.prev.clone(),
                exit: Vec::new(),
                changes: Vec::new(),
                items: std::mem::take(&mut self.votes),
            });
        }
        if let Some(f) = self.floor.as_mut() {
            f.steps[1] = step;
            // The room type is set on entry; read it once the room is there.
            if matches!(f.room.as_str(), "Unassigned" | "Map") {
                f.room = room_name(g);
            }
            if f.event.is_none() {
                if let Some(e) = g.run.as_deref().and_then(|r| r.event.as_ref()) {
                    f.event = Some(self.gl.event(e.id));
                }
            }
        }
    }

    fn close_floor(&mut self) {
        if let Some(mut f) = self.floor.take() {
            f.exit = self.prev.clone();
            // The moment between acts belongs to the floor before it (the boss's rewards can still
            // be taken after the act has changed): merge it there unless something was filed on it.
            if f.room == "ActStart" && f.items.is_empty() {
                if let Some(prev) = self.floors.last_mut() {
                    prev.exit = f.exit;
                    prev.changes = snap::all_changes(&prev.enter, &prev.exit);
                    prev.steps[1] = prev.steps[1].max(f.steps[1]);
                    return;
                }
            }
            f.changes = snap::all_changes(&f.enter, &f.exit);
            self.floors.push(f);
        }
    }

    // -------------------------------------------------------------- fights

    fn open_combat(&mut self, g: &Game, start_events: Vec<Event>) {
        let c = g.combat();
        let encounter = c.encounter.map(|e| self.gl.encounter(e));
        if let Some(f) = self.floor.as_mut() {
            if f.encounter.is_none() {
                f.encounter = encounter.clone();
            }
        }
        let players = (0..g.players.len()).map(|k| CombatPlayer { seat: k as u8, hp_start: self.prev[k].hp, max_hp: self.prev[k].max_hp, ..Default::default() }).collect();
        let mut oc = OpenCombat {
            rec: Combat {
                idx: self.combats,
                encounter,
                room: id(c.room_type),
                enemies: Vec::new(),
                result: "unfinished".into(),
                rounds: 0,
                players,
                creatures: Vec::new(),
                enemy_sources: Vec::new(),
                start_events,
                actions: Vec::new(),
            },
            seen: HashSet::new(),
            piles_round: vec![i32::MIN; g.players.len()],
            triggers: HashMap::new(),
            relics: vec![None; g.players.len()],
        };
        self.combats += 1;
        note_creatures(g, &mut self.gl, &mut oc);
        self.combat = Some(oc);
    }

    fn close_combat(&mut self, g: &Game) {
        let Some(mut oc) = self.combat.take() else { return };
        let c = g.combat.as_deref();
        let won = c.is_some_and(|c| c.ended && c.victory);
        let lost = !won && (g.lost || (0..g.players.len()).all(|k| g.creatures[k].hp <= 0));
        let rec = &mut oc.rec;
        rec.result = if won { "win" } else if lost { "loss" } else { "unfinished" }.into();
        rec.rounds = rec.rounds.max(c.map_or(0, |c| c.round));
        // Spawned creatures that died within one step are only in the log.
        for e in rec.start_events.iter().chain(rec.actions.iter().flat_map(|a| &a.events)) {
            if let Ev::Spawn { cid, monster } = &e.ev {
                if oc.seen.insert(*cid) {
                    rec.creatures.push(CreatureInfo { cid: *cid, kind: "monster".into(), seat: None, monster: monster.clone() });
                }
            }
        }
        rec.creatures.sort_by_key(|x| x.cid);
        for k in 0..g.players.len() {
            rec.players[k].hp_end = g.creatures[k].hp;
            rec.players[k].max_hp = g.creatures[k].max_hp;
        }
        tally(rec, &oc.triggers);
        for p in &rec.players {
            let t = &mut self.totals[p.seat as usize];
            t.0 += p.damage_dealt;
            t.1 += p.damage_taken;
            t.2 += p.cards_played;
            let run = &mut self.run_sources[p.seat as usize];
            for st in &p.sources {
                add_stat(run.entry((st.kind.clone(), st.id.clone())).or_insert_with(|| SourceStat { kind: st.kind.clone(), id: st.id.clone(), ..Default::default() }), st);
            }
        }
        let floor = self.floor.as_ref().map_or(g.total_floor, |f| f.floor);
        self.results.push((won, lost, floor, rec.room.clone(), rec.encounter.clone()));
        self.push_item(None, Item::Combat(oc.rec));
    }

    // -------------------------------------------------------------- the end

    /// Closes everything and builds the document.
    pub fn finish(mut self, sim: &Sim, policy: PolicyInfo, augments: Vec<Augment>, steps: u64, wall_ms: f64) -> RunDoc {
        let g = &sim.g;
        let (victory, finished) = match sim.context() {
            Context::RunOver { victory } => (victory, true),
            // A sandbox fight (one staged fight, no run) ends with the fight.
            Context::CombatOver { victory } if g.run.is_none() => (victory, true),
            Context::GameOver | Context::CombatOver { .. } => (false, g.lost || sim.acting_players().is_empty()),
            _ => (false, false),
        };
        if let Some(d) = self.decision.take() {
            self.file_decision(d, true);
        }
        for v in std::mem::take(&mut self.votes) {
            self.push_item(None, v);
        }
        if self.combat.is_some() {
            self.close_combat(g);
        }
        self.prev = snap::player_states(g, &mut self.gl, &mut self.copies);
        self.close_floor();
        if let Some(m) = self.act.take() {
            self.acts.push(m);
        }
        let lost = g.lost || (0..g.players.len()).all(|k| g.creatures[k].hp <= 0);
        let outcome = if victory {
            "victory"
        } else if lost {
            "defeat"
        } else if finished {
            "stuck"
        } else {
            "truncated"
        };
        let last_floor = self.floors.last();
        let death = (outcome == "defeat").then(|| match self.results.last().filter(|r| r.1) {
            Some(r) => Death { floor: r.2, room: r.3.clone(), encounter: r.4.clone(), event: None },
            None => Death { floor: g.total_floor, room: room_name(g), encounter: None, event: last_floor.and_then(|f| f.event.clone()) },
        });
        let s = run_summary(g);
        let players = g
            .players
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let ps = &self.prev[k];
                PlayerEnd {
                    seat: k as u8,
                    character: id(p.character),
                    hp: ps.hp,
                    max_hp: ps.max_hp,
                    gold: ps.gold,
                    alive: g.creatures[k].hp > 0,
                    deck: ps.deck.clone(),
                    relics: ps.relics.clone(),
                    potions: ps.potions.clone(),
                    damage_dealt: self.totals[k].0,
                    damage_taken: self.totals[k].1,
                    cards_played: self.totals[k].2,
                    sources: sorted(self.run_sources[k].values().cloned().collect()),
                }
            })
            .collect();
        let summary = RunSummary {
            outcome: outcome.into(),
            floor: s.floors,
            act: s.act,
            bosses_slain: s.bosses_slain,
            elites_slain: s.elites_slain,
            combats: self.results.len() as u32,
            combats_won: self.results.iter().filter(|r| r.0).count() as u32,
            death,
            steps,
            wall_ms,
            final_state_hash: format!("{:016x}", sim.state_hash()),
            players,
            unported: self.gl.unported(),
        };
        let header = RunHeader { batch_id: self.batch_id, run_id: self.run_id, seed: g.seed_string.clone(), ascension: g.ascension, characters: g.players.iter().map(|p| id(p.character)).collect(), policy, augments };
        RunDoc { schema_version: SCHEMA_VERSION, header, summary, acts: self.acts, floors: self.floors, actions: self.actions, glossary: self.gl }
    }
}

/// Adds the fight's creatures not seen yet to its roster.
fn note_creatures(g: &Game, gl: &mut Glossary, oc: &mut OpenCombat) {
    let c = g.combat();
    let n = g.players.len();
    let pets = c.pcs.iter().flat_map(|p| p.pets.iter());
    for &cid in c.allies.iter().chain(c.enemies.iter()).chain(pets) {
        if !oc.seen.insert(cid.0) || cid.idx() >= g.creatures.len() {
            continue;
        }
        let cr = g.creature(cid);
        let monster = cr.monster.as_ref().map(|m| gl.monster(m.id));
        let info = if cid.idx() < n {
            CreatureInfo { cid: cid.0, kind: "player".into(), seat: Some(cid.0 as u8), monster: None }
        } else if cr.is_pet || cr.side == CombatSide::Player {
            CreatureInfo { cid: cid.0, kind: "pet".into(), seat: cr.pet_owner.map(|p| p.0), monster }
        } else {
            if let Some(m) = &monster {
                if !oc.rec.enemies.contains(m) {
                    oc.rec.enemies.push(m.clone());
                }
            }
            CreatureInfo { cid: cid.0, kind: "monster".into(), seat: None, monster }
        };
        oc.rec.creatures.push(info);
    }
}

/// The seat a creature plays for: a player's own, a pet's owner's.
fn seat_of_creature(g: &Game, c: CreatureId) -> Option<u8> {
    if c.idx() < g.players.len() {
        return Some(c.0 as u8);
    }
    g.creatures.get(c.idx()).and_then(|cr| cr.pet_owner).map(|p| p.0)
}

/// Adds one to the trigger count of each source for every distinct call among `events`.
fn count_triggers(triggers: &mut HashMap<Source, u32>, events: &[Event], calls: &[u32]) {
    let mut seen: HashSet<(&Source, u32)> = HashSet::new();
    for (e, &call) in events.iter().zip(calls) {
        if let Some(by) = e.by.as_ref().filter(|_| call > 0) {
            if seen.insert((by, call)) {
                *triggers.entry(by.clone()).or_default() += 1;
            }
        }
    }
}

fn add_stat(a: &mut SourceStat, b: &SourceStat) {
    a.damage += b.damage;
    a.damage_to_players += b.damage_to_players;
    a.block += b.block;
    a.heal += b.heal;
    a.kills += b.kills;
    a.triggers += b.triggers;
    a.modified += b.modified;
}

/// Most damage first, then most block, then most triggers.
fn sorted(mut v: Vec<SourceStat>) -> Vec<SourceStat> {
    v.sort_by(|a, b| {
        (b.damage, b.damage_to_players, b.block, b.heal, b.triggers, b.modified)
            .cmp(&(a.damage, a.damage_to_players, a.block, a.heal, a.triggers, a.modified))
            .then_with(|| (&a.kind, &a.id).cmp(&(&b.kind, &b.id)))
    });
    v
}

/// The entry of `s` in `stats` (per seat, the last one for sources that work for no player).
fn stat<'a>(stats: &'a mut [BTreeMap<(String, String), SourceStat>], s: &Source) -> &'a mut SourceStat {
    let n = stats.len() - 1;
    let k = s.seat.map(|x| x as usize).filter(|&x| x < n).unwrap_or(n);
    stats[k].entry((s.kind.clone(), s.id.clone())).or_insert_with(|| SourceStat { kind: s.kind.clone(), id: s.id.clone(), ..Default::default() })
}

/// Per-player totals of a fight, and what each source did, from its events.
fn tally(rec: &mut Combat, triggers: &HashMap<Source, u32>) {
    let creatures = rec.creatures.clone();
    let seat_of = |cid: u16| creatures.iter().find(|c| c.cid == cid && c.kind != "monster").and_then(|c| c.seat);
    let is_player = |cid: u16| creatures.iter().any(|c| c.cid == cid && c.kind == "player");
    let is_enemy = |cid: u16| !creatures.iter().any(|c| c.cid == cid && c.kind != "monster");
    let mut players = std::mem::take(&mut rec.players);
    let n = players.len();
    // Per seat, then the enemies' (sources that work for no player).
    let mut stats: Vec<BTreeMap<(String, String), SourceStat>> = vec![BTreeMap::new(); n + 1];
    let start = rec.start_events.iter().map(|e| (None, e));
    let acts = rec.actions.iter().flat_map(|a| a.events.iter().map(move |e| (Some(a.player), e)));
    for (actor, e) in start.chain(acts) {
        match e.ev {
            Ev::Damage { src, tgt, blocked, unblocked, killed } => {
                if is_player(tgt) {
                    let p = &mut players[tgt as usize];
                    p.damage_taken += unblocked as i64;
                    p.damage_blocked += blocked as i64;
                    if let Some(b) = &e.by {
                        stat(&mut stats, b).damage_to_players += unblocked as i64;
                    }
                } else if is_enemy(tgt) {
                    // It counts for the player whose card, relic or applied power did it (poison
                    // has no dealer; Thorns given to an ally is the giver's), else the dealer's.
                    if let Some(s) = e.by.as_ref().and_then(|b| b.seat).or_else(|| src.and_then(seat_of)) {
                        let p = &mut players[s as usize];
                        p.damage_dealt += (blocked + unblocked) as i64;
                        p.kills += killed as u32;
                    }
                    if let Some(b) = &e.by {
                        let st = stat(&mut stats, b);
                        st.damage += (blocked + unblocked) as i64;
                        st.kills += killed as u32;
                    }
                }
                for m in &e.mods {
                    stat(&mut stats, m).modified += 1;
                }
            }
            Ev::Block { tgt, amount } if is_player(tgt) => {
                players[tgt as usize].block_gained += amount as i64;
                if let Some(b) = &e.by {
                    stat(&mut stats, b).block += amount as i64;
                }
                for m in &e.mods {
                    stat(&mut stats, m).modified += 1;
                }
            }
            Ev::Heal { tgt, amount } if is_player(tgt) => {
                if let Some(b) = &e.by {
                    stat(&mut stats, b).heal += amount as i64;
                }
            }
            Ev::Play { seat, .. } => {
                if let Some(p) = players.get_mut(seat as usize) {
                    p.cards_played += 1;
                }
            }
            Ev::Energy { delta } if delta < 0 => {
                if let Some(a) = actor {
                    players[a as usize].energy_spent -= delta as i64;
                }
            }
            Ev::Potion { .. } => {
                if let Some(a) = actor {
                    players[a as usize].potions_used += 1;
                }
            }
            _ => {}
        }
    }
    for (s, &count) in triggers {
        stat(&mut stats, s).triggers += count;
    }
    for (k, p) in players.iter_mut().enumerate() {
        p.sources = sorted(std::mem::take(&mut stats[k]).into_values().collect());
    }
    rec.enemy_sources = sorted(std::mem::take(&mut stats[n]).into_values().collect());
    rec.players = players;
}
