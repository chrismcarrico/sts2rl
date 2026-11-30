//! Python binding (`sts2rl._native`): the simulator, the agent view of it and the tensor
//! encoding. The Python package `env/sts2rl` wraps this; see its `sim.py` for the typed surface.
//!
//! Actions cross the boundary as `(kind, a, b)` triples: `("play_card", hand, target)`,
//! `("use_potion", slot, target)`, `("discard_potion", slot, None)`, `("end_turn", None, None)`,
//! `("select", idx, None)`, `("deselect", idx, None)`, `("confirm", None, None)`,
//! `("skip", None, None)`, `("travel", col, row)`. A target is a creature number as the
//! observation gives it (`enemies[i].creature`), or `None`.

use numpy::{PyArray1, PyArrayMethods};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};
use pythonize::{depythonize, pythonize};

use sts2::core::api::SandboxSpawn;
use sts2::*;
use sts2_agent::encode::{self, Encoded};
use sts2::core::state::PlayerId;
use sts2_agent::{actions, observe_for};
use sts2_runlog::schema::{Augment, Manifest, PolicyInfo, PolicyOutput, RunDoc};
use sts2_runlog::Recorder;

type Triple = (String, Option<i64>, Option<i64>);

fn err(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

macro_rules! by_name {
    ($ty:ident, $name:expr) => {
        $ty::ALL.iter().copied().find(|x| x.name() == $name).ok_or_else(|| err(format!(concat!("unknown ", stringify!($ty), ": {}"), $name)))
    };
}

fn to_triple(a: Action) -> Triple {
    let t = |c: Option<CreatureId>| c.map(|c| c.0 as i64);
    match a {
        Action::PlayCard { hand, target } => ("play_card".into(), Some(hand as i64), t(target)),
        Action::UsePotion { slot, target } => ("use_potion".into(), Some(slot as i64), t(target)),
        Action::DiscardPotion { slot } => ("discard_potion".into(), Some(slot as i64), None),
        Action::EndTurn => ("end_turn".into(), None, None),
        Action::Select { idx } => ("select".into(), Some(idx as i64), None),
        Action::Deselect { idx } => ("deselect".into(), Some(idx as i64), None),
        Action::Confirm => ("confirm".into(), None, None),
        Action::Skip => ("skip".into(), None, None),
        Action::Travel { col, row } => ("travel".into(), Some(col as i64), Some(row as i64)),
    }
}

fn from_triple(t: &Triple) -> PyResult<Action> {
    let need = |v: Option<i64>| v.ok_or_else(|| err(format!("action {:?} needs an argument", t.0)));
    let target = |v: Option<i64>| v.map(|c| CreatureId(c as u16));
    Ok(match t.0.as_str() {
        "play_card" => Action::PlayCard { hand: need(t.1)? as u8, target: target(t.2) },
        "use_potion" => Action::UsePotion { slot: need(t.1)? as u8, target: target(t.2) },
        "discard_potion" => Action::DiscardPotion { slot: need(t.1)? as u8 },
        "end_turn" => Action::EndTurn,
        "select" => Action::Select { idx: need(t.1)? as u16 },
        "deselect" => Action::Deselect { idx: need(t.1)? as u16 },
        "confirm" => Action::Confirm,
        "skip" => Action::Skip,
        "travel" => Action::Travel { col: need(t.1)? as i8, row: need(t.2)? as i8 },
        other => return Err(err(format!("unknown action kind {other:?}"))),
    })
}

/// A run being recorded (`Sim.record_start`).
struct Recording {
    rec: Recorder,
    policy: PolicyInfo,
    augments: Vec<Augment>,
    steps: u64,
    started: std::time::Instant,
}

/// What the policy thought of the next step: probabilities over the action layout, a value.
struct NextOutput {
    /// The player whose step it is for (`None`: whoever steps next).
    player: Option<u8>,
    probs: Option<Vec<f32>>,
    value: Option<f32>,
    extra: Option<serde_json::Value>,
}

#[pyclass(module = "sts2rl._native")]
struct Sim {
    sim: sts2::Sim,
    enc: Encoded,
    recording: Option<Recording>,
    next_output: Option<NextOutput>,
    /// Whether Python asked for the event log (the recorder needs it on regardless).
    user_log: bool,
    /// The log the recorder drained, kept for `drain_events` while `user_log`.
    events_buf: Vec<LogEvent>,
}

impl Sim {
    fn wrap(mut sim: sts2::Sim) -> Sim {
        sim.log_enabled = false;
        // What run setup logged (Neow's heal, ...) is not part of any step.
        sim.drain_events();
        Sim { sim, enc: Encoded::new(), recording: None, next_output: None, user_log: false, events_buf: Vec::new() }
    }

    /// Ends the recording and builds the run document.
    fn finish_recording(&mut self, wall_ms: Option<f64>) -> PyResult<RunDoc> {
        let r = self.recording.take().ok_or_else(|| err("not recording (call record_start first)"))?;
        self.sim.log_enabled = self.user_log;
        let wall = wall_ms.unwrap_or_else(|| r.started.elapsed().as_secs_f64() * 1e3);
        Ok(r.rec.finish(&self.sim, r.policy, r.augments, r.steps, wall))
    }

    /// A copy or a restored save: keeps its log setting, records nothing.
    fn wrap_keep_log(sim: sts2::Sim) -> Sim {
        let user_log = sim.log_enabled;
        Sim { sim, enc: Encoded::new(), recording: None, next_output: None, user_log, events_buf: Vec::new() }
    }

    /// `player`, or the player the game is waiting on.
    fn who(&self, player: Option<u8>) -> PyResult<PlayerId> {
        match player {
            Some(p) if (p as usize) < self.sim.players() => Ok(PlayerId(p)),
            Some(p) => Err(err(format!("no player {p} (the game has {})", self.sim.players()))),
            None => Ok(self.sim.default_actor()),
        }
    }

    fn take(&mut self, who: PlayerId, a: Action) -> PyResult<()> {
        let legal: Vec<Action> = self.sim.legal_actions_for(who).to_vec();
        if !legal.contains(&a) {
            return Err(err(format!("illegal action {a:?} for player {} in {:?}", who.0, self.sim.context())));
        }
        // The policy's view applies to this step only (steps taken for it, like a single legal
        // action, have none). One meant for another player waits for that player's step.
        let out = match &self.next_output {
            Some(o) if o.player.is_some_and(|p| p != who.0) => None,
            _ => self.next_output.take(),
        };
        let Some(r) = self.recording.as_mut() else {
            self.sim.step_as(who, a);
            return Ok(());
        };
        // Probabilities over the action layout, re-indexed by the engine's legal actions.
        let policy = out.map(|o| PolicyOutput {
            probs: o.probs.map(|p| legal.iter().map(|x| actions::encode(&self.sim.g, who, *x).and_then(|i| p.get(i).copied()).unwrap_or(0.0)).collect()),
            value: o.value,
            extra: o.extra,
        });
        r.rec.before_with(&self.sim, who, &legal, &a, r.steps, policy);
        self.sim.step_as(who, a);
        r.steps += 1;
        let log = self.sim.drain_log();
        if self.user_log {
            self.events_buf.extend(log.iter().map(|(e, _)| e.clone()));
        }
        r.rec.after_log(&self.sim, log);
        Ok(())
    }
}

#[pymethods]
impl Sim {
    /// A new run, stopped at its first decision.
    #[staticmethod]
    #[pyo3(signature = (seed, character, ascension=0))]
    fn new_run(seed: &str, character: &str, ascension: u8) -> PyResult<Sim> {
        sts2::init();
        if ascension > 10 {
            return Err(err("ascension is 0..=10"));
        }
        Ok(Sim::wrap(sts2::Sim::new_run(seed, by_name!(CharacterId, character)?, ascension)))
    }

    /// A new co-op run with one player per character (2 to 4), stopped at its first decision.
    #[staticmethod]
    #[pyo3(signature = (seed, characters, ascension=0))]
    fn new_coop_run(seed: &str, characters: Vec<String>, ascension: u8) -> PyResult<Sim> {
        sts2::init();
        if ascension > 10 {
            return Err(err("ascension is 0..=10"));
        }
        if characters.is_empty() || characters.len() > sts2::core::state::MAX_PLAYERS {
            return Err(err("1 to 4 characters"));
        }
        let chars: Vec<CharacterId> = characters.iter().map(|c| by_name!(CharacterId, c.as_str())).collect::<PyResult<_>>()?;
        Ok(Sim::wrap(sts2::Sim::new_coop_run(seed, &chars, ascension)))
    }

    /// A co-op game without a run, for single fights: one player per character, each with their
    /// character's own deck, relics and potions. Follow with `start_combat`.
    #[staticmethod]
    #[pyo3(signature = (seed, characters, ascension=0, act=0, floor=1))]
    fn sandbox_coop(seed: &str, characters: Vec<String>, ascension: u8, act: i32, floor: i32) -> PyResult<Sim> {
        sts2::init();
        if characters.is_empty() || characters.len() > sts2::core::state::MAX_PLAYERS {
            return Err(err("1 to 4 characters"));
        }
        let specs: Vec<SandboxSpec> = characters
            .iter()
            .map(|c| {
                let mut spec = SandboxSpec::new(seed, by_name!(CharacterId, c.as_str())?);
                spec.ascension = ascension;
                spec.act_index = act;
                spec.total_floor = floor;
                Ok(spec)
            })
            .collect::<PyResult<_>>()?;
        Ok(Sim::wrap(sts2::Sim::sandbox_coop(&specs)))
    }

    /// The number of players.
    fn players(&self) -> usize {
        self.sim.players()
    }

    /// The players the game is waiting on, in slot order.
    fn acting_players(&self) -> Vec<usize> {
        self.sim.acting_players().into_iter().map(|p| p.idx()).collect()
    }

    /// A game without a run, for single fights: follow with `start_combat`. `deck` is a list of
    /// `(card name, upgrade level)`; `None` for deck or relics means the character's own.
    #[staticmethod]
    #[pyo3(signature = (seed, character, ascension=0, deck=None, relics=None, potions=None, hp=None, max_hp=None, gold=None, act=0, floor=1))]
    #[allow(clippy::too_many_arguments)]
    fn sandbox(
        seed: &str,
        character: &str,
        ascension: u8,
        deck: Option<Vec<(String, u8)>>,
        relics: Option<Vec<String>>,
        potions: Option<Vec<String>>,
        hp: Option<i32>,
        max_hp: Option<i32>,
        gold: Option<i32>,
        act: i32,
        floor: i32,
    ) -> PyResult<Sim> {
        sts2::init();
        let mut spec = SandboxSpec::new(seed, by_name!(CharacterId, character)?);
        spec.ascension = ascension;
        if let Some(d) = deck {
            spec.deck = Some(d.iter().map(|(n, u)| Ok((by_name!(CardId, n.as_str())?, *u))).collect::<PyResult<_>>()?);
        }
        if let Some(r) = relics {
            spec.relics = Some(r.iter().map(|n| by_name!(RelicId, n.as_str())).collect::<PyResult<_>>()?);
        }
        if let Some(p) = potions {
            spec.potions = p.iter().map(|n| by_name!(PotionId, n.as_str())).collect::<PyResult<_>>()?;
        }
        spec.hp = hp;
        spec.max_hp = max_hp;
        spec.gold = gold;
        spec.act_index = act;
        spec.total_floor = floor;
        Ok(Sim::wrap(sts2::Sim::sandbox(&spec)))
    }

    /// Starts a fight in a sandbox game: an `encounter`, or `monsters` by name. With `layout` (an
    /// encounter name) and `slots`, each monster stands in that slot of the layout encounter.
    #[pyo3(signature = (encounter=None, monsters=None, layout=None, slots=None))]
    fn start_combat(&mut self, encounter: Option<&str>, monsters: Option<Vec<String>>, layout: Option<&str>, slots: Option<Vec<Option<u8>>>) -> PyResult<()> {
        if self.sim.g.in_run() {
            return Err(err("start_combat is for sandbox games"));
        }
        let combat = match (encounter, monsters) {
            (Some(e), None) => {
                let id = by_name!(EncounterId, e)?;
                if id == EncounterId::BattlewornDummyEventEncounter {
                    return Err(err("BattlewornDummyEventEncounter needs its event's setting; fight monsters=[\"BattleFriendV1\"] (or V2, V3) instead"));
                }
                SandboxCombat::Encounter(id)
            }
            (None, Some(m)) => {
                let ids: Vec<MonsterId> = m.iter().map(|n| by_name!(MonsterId, n.as_str())).collect::<PyResult<_>>()?;
                match layout {
                    None => SandboxCombat::Monsters(ids),
                    Some(l) => {
                        let layout = by_name!(EncounterId, l)?;
                        let slots = slots.unwrap_or_else(|| (0..ids.len() as u8).map(Some).collect());
                        if slots.len() != ids.len() || slots.iter().flatten().any(|s| *s as usize >= layout.def().slots.len()) {
                            return Err(err("slots: one per monster, each an index into the layout encounter's slots"));
                        }
                        SandboxCombat::Spawns { layout, spawns: ids.iter().zip(slots).map(|(m, slot)| SandboxSpawn { monster: *m, slot, setup: [0; 2] }).collect() }
                    }
                }
            }
            _ => return Err(err("give either encounter or monsters")),
        };
        self.sim.start_combat(combat);
        Ok(())
    }

    /// `"CombatPlay"`, `"Choice"`, `"CombatOver"`, `"GameOver"`, `"Map"` or `"RunOver"`.
    fn context(&self) -> &'static str {
        match self.sim.context() {
            Context::CombatPlay => "CombatPlay",
            Context::Choice(_) => "Choice",
            Context::CombatOver { .. } => "CombatOver",
            Context::GameOver => "GameOver",
            Context::Map => "Map",
            Context::RunOver { .. } => "RunOver",
        }
    }

    /// Nothing is left to decide: the run is over, or the sandbox fight is.
    fn done(&mut self) -> bool {
        self.sim.legal_actions().is_empty()
    }

    /// Whether the finished run or fight was won (`None` while it is going on).
    fn victory(&self) -> Option<bool> {
        match self.sim.context() {
            Context::RunOver { victory } | Context::CombatOver { victory } => Some(victory),
            Context::GameOver => Some(false),
            _ => None,
        }
    }

    /// The legal actions of `player` (default: the player the game is waiting on).
    #[pyo3(signature = (player=None))]
    fn legal_actions(&mut self, player: Option<u8>) -> PyResult<Vec<Triple>> {
        let who = self.who(player)?;
        Ok(self.sim.legal_actions_for(who).iter().map(|a| to_triple(*a)).collect())
    }

    #[pyo3(signature = (action, player=None))]
    fn step(&mut self, action: Triple, player: Option<u8>) -> PyResult<()> {
        let a = from_triple(&action)?;
        let who = self.who(player)?;
        self.take(who, a)
    }

    /// The game as `player` sees it, as nested dicts and lists (`sts2_agent::obs::Observation`).
    #[pyo3(signature = (player=None))]
    fn observe<'py>(&self, py: Python<'py>, player: Option<u8>) -> PyResult<Bound<'py, PyAny>> {
        let who = self.who(player)?;
        pythonize(py, &observe_for(&self.sim, who)).map_err(|e| err(e.to_string()))
    }

    /// The complete game state, hidden information included (draw order, RNG, unrevealed rewards).
    fn raw_state<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        pythonize(py, &self.sim.g).map_err(|e| err(e.to_string()))
    }

    // ---- the numbered-action and tensor form

    /// The numbers of `player`'s legal actions in the fixed layout (`layout()["actions"]`); targets
    /// are numbered relative to that player.
    #[pyo3(signature = (player=None))]
    fn legal_action_indices(&mut self, player: Option<u8>) -> PyResult<Vec<usize>> {
        let who = self.who(player)?;
        let legal: Vec<Action> = self.sim.legal_actions_for(who).to_vec();
        Ok(legal.into_iter().filter_map(|a| actions::encode(&self.sim.g, who, a)).collect())
    }

    /// An `int8` array of the action space's size: 1 for `player`'s legal actions.
    #[pyo3(signature = (player=None))]
    fn action_mask<'py>(&mut self, py: Python<'py>, player: Option<u8>) -> PyResult<Bound<'py, PyArray1<i8>>> {
        let who = self.who(player)?;
        let mut mask = vec![0u8; actions::N];
        actions::mask(&mut self.sim, who, &mut mask);
        Ok(PyArray1::from_iter(py, mask.into_iter().map(|m| m as i8)))
    }

    #[pyo3(signature = (index, player=None))]
    fn step_index(&mut self, index: usize, player: Option<u8>) -> PyResult<()> {
        let who = self.who(player)?;
        let a = actions::decode(&mut self.sim, who, index).ok_or_else(|| err(format!("action {index} is not legal for player {} in {:?}", who.0, self.sim.context())))?;
        // Through `take`, like every step, so that a recording sees it.
        self.take(who, a)
    }

    #[pyo3(signature = (index, player=None))]
    fn action_of_index(&mut self, index: usize, player: Option<u8>) -> PyResult<Option<Triple>> {
        let who = self.who(player)?;
        Ok(actions::decode(&mut self.sim, who, index).map(to_triple))
    }

    #[pyo3(signature = (action, player=None))]
    fn index_of_action(&self, action: Triple, player: Option<u8>) -> PyResult<Option<usize>> {
        let who = self.who(player)?;
        Ok(actions::encode(&self.sim.g, who, from_triple(&action)?))
    }

    /// `player`'s observation as arrays: for every group `g` of `layout()["groups"]`, `"{g}_ids"`
    /// (`int32`, rows x id columns) and `"{g}_feats"` (`float32`, rows x features); `"counts"`
    /// (`int32`, rows in use per group). Returns `(arrays, overflow)`.
    #[pyo3(signature = (player=None))]
    fn encode<'py>(&mut self, py: Python<'py>, player: Option<u8>) -> PyResult<(Bound<'py, PyDict>, u32)> {
        let who = self.who(player)?;
        encode::encode(&observe_for(&self.sim, who), &mut self.enc);
        let out = PyDict::new(py);
        let groups = encode::layout();
        for (g, a) in groups.iter().zip(&self.enc.groups) {
            out.set_item(format!("{}_ids", g.name), PyArray1::from_slice(py, &a.ids).reshape([g.rows, g.ids.len()])?)?;
            out.set_item(format!("{}_feats", g.name), PyArray1::from_slice(py, &a.feats).reshape([g.rows, g.feats.len()])?)?;
        }
        out.set_item("counts", PyArray1::from_iter(py, self.enc.groups.iter().map(|a| a.count)))?;
        Ok((out, self.enc.overflow))
    }

    // ---- bookkeeping

    /// Cheap numbers for reward shaping.
    /// `player`'s numbers (default: the player the game is waiting on); `team_hp` sums every player.
    #[pyo3(signature = (player=None))]
    fn stats<'py>(&self, py: Python<'py>, player: Option<u8>) -> PyResult<Bound<'py, PyDict>> {
        let who = self.who(player)?;
        let g = &self.sim.g;
        let d = PyDict::new(py);
        let p = g.creature(who.creature());
        d.set_item("player", who.0)?;
        d.set_item("floor", g.total_floor)?;
        d.set_item("act", g.act_index)?;
        d.set_item("hp", p.hp)?;
        d.set_item("max_hp", p.max_hp)?;
        d.set_item("team_hp", g.player_ids().map(|q| g.creature(q.creature()).hp).sum::<i32>())?;
        d.set_item("gold", g.player(who).gold)?;
        d.set_item("deck", g.player(who).deck.len())?;
        d.set_item("relics", g.player(who).relics.len())?;
        let combat = g.combat.as_deref().filter(|c| !c.ended);
        d.set_item("in_combat", combat.is_some())?;
        d.set_item("enemy_hp", combat.map_or(0, |c| c.enemies.iter().filter(|e| g.is_alive(**e)).map(|e| g.creature(*e).hp).sum::<i32>()))?;
        d.set_item("victory", self.victory())?;
        Ok(d)
    }

    /// Whether the event log is recorded (off by default: it costs time).
    #[getter]
    fn get_log_enabled(&self) -> bool {
        if self.recording.is_some() {
            self.user_log
        } else {
            self.sim.log_enabled
        }
    }
    #[setter]
    fn set_log_enabled(&mut self, on: bool) {
        self.user_log = on;
        // While recording, the recorder keeps the engine's log on and shares what it drains.
        if self.recording.is_none() {
            self.sim.log_enabled = on;
        }
    }

    /// What happened since the last call (needs `log_enabled`).
    fn drain_events<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let events = if self.recording.is_some() { std::mem::take(&mut self.events_buf) } else { self.sim.drain_events() };
        pythonize(py, &events).map_err(|e| err(e.to_string()))
    }

    // ---- recording runs for the dashboard (see `sts2-runlog`)

    /// Starts recording this game as run `run_id` of batch `batch_id`. `policy` is
    /// `{"name", "kind", "details"}`; `augments` lists `{"name", "params", "affects"}` (a staged
    /// fight's setup, say). Call right after creating the game, before any step.
    #[pyo3(signature = (batch_id, run_id, policy, augments=None))]
    fn record_start(&mut self, batch_id: &str, run_id: u64, policy: &Bound<'_, PyAny>, augments: Option<&Bound<'_, PyAny>>) -> PyResult<()> {
        let policy: PolicyInfo = depythonize(policy).map_err(|e| err(format!("policy: {e}")))?;
        let augments: Vec<Augment> = match augments {
            Some(a) => depythonize(a).map_err(|e| err(format!("augments: {e}")))?,
            None => Vec::new(),
        };
        let rec = Recorder::new(batch_id, run_id, &mut self.sim);
        self.events_buf.clear();
        self.recording = Some(Recording { rec, policy, augments, steps: 0, started: std::time::Instant::now() });
        Ok(())
    }

    #[getter]
    fn recording(&self) -> bool {
        self.recording.is_some()
    }

    /// What the policy thinks of the next step, recorded with it: `probs` over the action layout
    /// (`layout()["actions"]`), a `value` estimate, anything else in `extra`. With `player`, it is
    /// for that player's next step (co-op: other players' steps in between don't take it).
    #[pyo3(signature = (probs=None, value=None, extra=None, player=None))]
    fn set_policy_output(&mut self, probs: Option<Vec<f32>>, value: Option<f32>, extra: Option<&Bound<'_, PyAny>>, player: Option<u8>) -> PyResult<()> {
        if let Some(p) = player.filter(|&p| p as usize >= self.sim.players()) {
            return Err(err(format!("no player {p} (the game has {})", self.sim.players())));
        }
        let extra = match extra {
            Some(x) => Some(depythonize::<serde_json::Value>(x).map_err(|e| err(format!("extra: {e}")))?),
            None => None,
        };
        self.next_output = Some(NextOutput { player, probs, value, extra });
        Ok(())
    }

    /// Ends the recording and returns the run document as JSON (`RunLogWriter.add` writes it
    /// instead).
    #[pyo3(signature = (wall_ms=None))]
    fn record_finish(&mut self, wall_ms: Option<f64>) -> PyResult<String> {
        let doc = self.finish_recording(wall_ms)?;
        serde_json::to_string(&doc).map_err(|e| err(e.to_string()))
    }

    fn state_hash(&self) -> u64 {
        self.sim.state_hash()
    }

    fn clone(&self) -> Sim {
        Sim::wrap_keep_log(self.sim.clone())
    }

    fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.sim.to_bytes())
    }

    #[staticmethod]
    fn from_bytes(data: &[u8]) -> PyResult<Sim> {
        sts2::init();
        let sim = sts2::Sim::from_bytes(data).map_err(err)?;
        Ok(Sim::wrap_keep_log(sim))
    }

    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<(Bound<'py, PyAny>, (Bound<'py, PyBytes>,))> {
        let py = slf.py();
        let ctor = slf.get_type().getattr("from_bytes")?;
        Ok((ctor, (slf.borrow().to_bytes(py),)))
    }
}

/// The tensor groups and the action numbering:
/// `{"groups": [{"name", "rows", "ids": [{"name", "vocab"}], "feats": [names]}],
///   "actions": {"n", "segments": [(name, first, size)], "max_hand", "max_targets", "max_potions", "max_options", "map_cols"}}`.
#[pyfunction]
fn layout(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let out = PyDict::new(py);
    let mut groups = Vec::new();
    for g in encode::layout() {
        let d = PyDict::new(py);
        d.set_item("name", g.name)?;
        d.set_item("rows", g.rows)?;
        let ids: Vec<Bound<PyDict>> = g
            .ids
            .iter()
            .map(|c| {
                let d = PyDict::new(py);
                d.set_item("name", c.name)?;
                d.set_item("vocab", c.vocab)?;
                Ok(d)
            })
            .collect::<PyResult<_>>()?;
        d.set_item("ids", ids)?;
        d.set_item("feats", g.feats)?;
        groups.push(d);
    }
    out.set_item("groups", groups)?;
    let a = PyDict::new(py);
    a.set_item("n", actions::N)?;
    a.set_item("segments", actions::SEGMENTS.to_vec())?;
    a.set_item("max_hand", actions::MAX_HAND)?;
    a.set_item("max_targets", actions::MAX_TARGETS)?;
    a.set_item("max_teammates", actions::MAX_TEAMMATES)?;
    a.set_item("max_potions", actions::MAX_POTIONS)?;
    a.set_item("max_options", actions::MAX_OPTIONS)?;
    a.set_item("map_cols", actions::MAP_COLS)?;
    out.set_item("actions", a)?;
    Ok(out)
}

/// The class names of one kind of content, in id order (id `i + 1` in the tensors is `names[i]`):
/// `card`, `relic`, `potion`, `power`, `monster`, `encounter`, `event`, `orb`, `enchantment`,
/// `affliction`, `character`.
#[pyfunction]
fn names(kind: &str) -> PyResult<Vec<&'static str>> {
    macro_rules! all {
        ($ty:ident) => {
            $ty::ALL.iter().map(|x| x.name()).collect()
        };
    }
    Ok(match kind {
        "card" => all!(CardId),
        "relic" => all!(RelicId),
        "potion" => all!(PotionId),
        "power" => all!(PowerId),
        "monster" => all!(MonsterId),
        "encounter" => all!(EncounterId),
        "event" => all!(EventId),
        "orb" => all!(OrbId),
        "enchantment" => all!(EnchantmentId),
        "affliction" => all!(AfflictionId),
        "character" => all!(CharacterId),
        other => return Err(err(format!("unknown kind {other:?}"))),
    })
}

/// Encounters by act (`0..=3` in the order the game numbers them) and room type
/// (`"Monster"`, `"Elite"`, `"Boss"`), for building combat scenarios.
#[pyfunction]
fn act_encounters(act: usize, room: &str) -> PyResult<Vec<&'static str>> {
    let order = sts2::core::gen::ACT_ORDER;
    let id = order.get(act).ok_or_else(|| err(format!("act is 0..{}", order.len())))?;
    let want = match room {
        "Monster" => RoomType::Monster,
        "Elite" => RoomType::Elite,
        "Boss" => RoomType::Boss,
        other => return Err(err(format!("unknown room type {other:?}"))),
    };
    Ok(id.def().encounters.iter().filter(|e| e.def().room == want).map(|e| e.name()).collect())
}

/// Writes a batch of recorded runs (the same files as `sts2-runlog run`): `manifest.json`,
/// `index.jsonl` and `runs/<id>.json.gz`, read by the dashboard.
#[pyclass(module = "sts2rl._native")]
struct RunLogWriter {
    writer: Option<sts2_runlog::BatchWriter>,
    tx: Option<std::sync::mpsc::Sender<sts2_runlog::writer::Encoded>>,
    manifest: Manifest,
    dir: std::path::PathBuf,
}

#[pymethods]
impl RunLogWriter {
    /// Creates `dir` (which must not exist unless `force`) and writes `manifest` (a dict of
    /// `sts2_runlog::schema::Manifest`).
    #[new]
    #[pyo3(signature = (dir, manifest, force=false))]
    fn new(dir: &str, manifest: &Bound<'_, PyAny>, force: bool) -> PyResult<RunLogWriter> {
        let manifest: Manifest = depythonize(manifest).map_err(|e| err(format!("manifest: {e}")))?;
        let dir = std::path::PathBuf::from(dir);
        let writer = sts2_runlog::BatchWriter::create(&dir, &manifest, force).map_err(|e| err(e.to_string()))?;
        let tx = writer.sender();
        Ok(RunLogWriter { writer: Some(writer), tx: Some(tx), manifest, dir })
    }

    /// Ends `sim`'s recording and writes the run.
    #[pyo3(signature = (sim, wall_ms=None))]
    fn add(&mut self, mut sim: PyRefMut<'_, Sim>, wall_ms: Option<f64>) -> PyResult<()> {
        let doc = sim.finish_recording(wall_ms)?;
        let enc = sts2_runlog::writer::Encoded::new(doc).map_err(|e| err(e.to_string()))?;
        self.tx.as_ref().ok_or_else(|| err("the writer is finished"))?.send(enc).map_err(|_| err("the writer thread stopped"))?;
        Ok(())
    }

    /// Waits for every run to be written and marks the batch finished; returns how many were.
    #[pyo3(signature = (wall_s, crashed=Vec::new()))]
    fn finish(&mut self, wall_s: f64, crashed: Vec<u64>) -> PyResult<u64> {
        drop(self.tx.take());
        let w = self.writer.take().ok_or_else(|| err("the writer is finished"))?;
        let n = w.finish().map_err(|e| err(e.to_string()))?;
        self.manifest.status = sts2_runlog::schema::BatchStatus { finished: true, completed: n, crashed, wall_s };
        sts2_runlog::writer::write_manifest(&self.dir, &self.manifest).map_err(|e| err(e.to_string()))?;
        Ok(n)
    }

    #[getter]
    fn dir(&self) -> String {
        self.dir.display().to_string()
    }
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    sts2::init();
    m.add_class::<Sim>()?;
    m.add_class::<RunLogWriter>()?;
    m.add("RUNLOG_SCHEMA_VERSION", sts2_runlog::schema::SCHEMA_VERSION)?;
    m.add_function(wrap_pyfunction!(layout, m)?)?;
    m.add_function(wrap_pyfunction!(names, m)?)?;
    m.add_function(wrap_pyfunction!(act_encounters, m)?)?;
    Ok(())
}
