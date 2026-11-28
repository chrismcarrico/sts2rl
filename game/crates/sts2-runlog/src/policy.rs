//! Policies that drive runs, behind one trait so agents can be plugged in later.
//!
//! The built-in ones are scripted: a uniformly random agent and a greedy one (plays a card when it
//! can, takes what it is offered). Either can be made *tanky*: the player gets a huge HP pool so
//! that a weak policy sees the later acts. Tanky is a test setting, not a way of playing; run
//! documents record it beside the policy (`PolicyInfo::tanky`). [`Replay`] plays a recorded run
//! back.

use std::collections::HashMap;

use sts2::core::dotnet::Rng;
use sts2::*;

use crate::codes;
use crate::schema::{PolicyInfo, PolicyOutput};

pub trait Policy: Send {
    /// Written to the run document.
    fn info(&self) -> PolicyInfo;
    /// Whether run `run_id` gets the huge HP pool (applied by the driver before the first step).
    fn tanky(&self, _run_id: u64) -> bool {
        false
    }
    /// Called once before run `run_id` starts.
    fn begin(&mut self, run_id: u64);
    /// Picks which of the players the game is waiting on acts next (co-op).
    fn actor(&mut self, sim: &Sim, acting: &[PlayerId]) -> PlayerId;
    /// Picks one of `legal` for `who`.
    fn act(&mut self, sim: &Sim, who: PlayerId, legal: &[Action]) -> Action;
    /// What the policy thought of the step `act` just chose (action probabilities aligned with
    /// `legal`, a value estimate). Recorded with the step.
    fn output(&mut self) -> Option<PolicyOutput> {
        None
    }
}

fn pick(rng: &mut Rng, pool: &[Action]) -> Action {
    pool[rng.next_int(pool.len() as i32) as usize]
}

fn plays(legal: &[Action]) -> Vec<Action> {
    legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. })).collect()
}

fn takes(sim: &Sim, legal: &[Action]) -> Vec<Action> {
    if !matches!(sim.context(), Context::Choice(_)) {
        return Vec::new();
    }
    legal.iter().copied().filter(|a| matches!(a, Action::Select { .. } | Action::Confirm)).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Random,
    Greedy,
}

/// One of the scripted styles, or `mix`, chosen by run id: `id % 8 == 7` greedy and tanky (so a
/// mixed batch reaches the later acts), `id % 8 == 3` greedy, otherwise random. `tanky` gives every
/// run the huge HP pool.
pub struct Scripted {
    fixed: Option<Style>,
    tanky: bool,
    style: Style,
    tanky_now: bool,
    rng: Rng,
}

impl Scripted {
    pub fn new(fixed: Option<Style>, tanky: bool) -> Scripted {
        Scripted { fixed, tanky, style: fixed.unwrap_or(Style::Random), tanky_now: tanky, rng: Rng::new(0) }
    }
    fn plan(&self, run_id: u64) -> (Style, bool) {
        match self.fixed {
            Some(s) => (s, self.tanky),
            None => match run_id % 8 {
                7 => (Style::Greedy, true),
                3 => (Style::Greedy, self.tanky),
                _ => (Style::Random, self.tanky),
            },
        }
    }
}

impl Policy for Scripted {
    fn info(&self) -> PolicyInfo {
        let name = match self.style {
            Style::Random => "random",
            Style::Greedy => "greedy",
        };
        PolicyInfo { name: name.into(), kind: "scripted".into(), tanky: self.tanky_now, details: None }
    }
    fn tanky(&self, run_id: u64) -> bool {
        self.plan(run_id).1
    }
    fn begin(&mut self, run_id: u64) {
        (self.style, self.tanky_now) = self.plan(run_id);
        self.rng = Rng::new(run_id as u32 ^ 0x5eed);
    }
    fn actor(&mut self, _sim: &Sim, acting: &[PlayerId]) -> PlayerId {
        if acting.len() == 1 {
            return acting[0];
        }
        acting[self.rng.next_int(acting.len() as i32) as usize]
    }
    fn act(&mut self, sim: &Sim, _who: PlayerId, legal: &[Action]) -> Action {
        let (p, t) = match self.style {
            Style::Random => return pick(&mut self.rng, legal),
            Style::Greedy => (plays(legal), takes(sim, legal)),
        };
        if !p.is_empty() && self.rng.next_int(8) != 0 {
            pick(&mut self.rng, &p)
        } else if !t.is_empty() && self.rng.next_int(6) != 0 {
            pick(&mut self.rng, &t)
        } else {
            pick(&mut self.rng, legal)
        }
    }
}

/// A recorded run to play back: its policy and its `[player, action code]` list.
#[derive(Clone)]
pub struct Recorded {
    pub policy: PolicyInfo,
    pub actions: Vec<(u8, String)>,
}

/// Plays back recorded actions. Panics when a recorded action is not legal, which means the
/// engine or the content changed since the run was recorded.
pub struct Replay {
    runs: HashMap<u64, Recorded>,
    current: Option<Recorded>,
    next: usize,
    run_id: u64,
}

impl Replay {
    pub fn new(runs: HashMap<u64, Recorded>) -> Replay {
        Replay { runs, current: None, next: 0, run_id: 0 }
    }
    fn peek(&self) -> (PlayerId, Action) {
        let cur = self.current.as_ref().expect("begin not called");
        let (p, code) = cur.actions.get(self.next).unwrap_or_else(|| panic!("run {}: ran out of recorded actions at step {}", self.run_id, self.next));
        let a = codes::decode(code).unwrap_or_else(|| panic!("run {}: bad action code {code:?}", self.run_id));
        (PlayerId(*p), a)
    }
}

impl Policy for Replay {
    fn info(&self) -> PolicyInfo {
        self.current.as_ref().map(|c| c.policy.clone()).unwrap_or(PolicyInfo { name: "replay".into(), kind: "replay".into(), tanky: false, details: None })
    }
    fn tanky(&self, run_id: u64) -> bool {
        self.runs.get(&run_id).or(self.current.as_ref()).is_some_and(|r| r.policy.tanky)
    }
    fn begin(&mut self, run_id: u64) {
        self.current = Some(self.runs.remove(&run_id).unwrap_or_else(|| panic!("no recorded actions for run {run_id}")));
        self.next = 0;
        self.run_id = run_id;
    }
    fn actor(&mut self, _sim: &Sim, acting: &[PlayerId]) -> PlayerId {
        let (p, _) = self.peek();
        assert!(acting.contains(&p), "run {}: step {}: recorded player {} is not acting ({acting:?})", self.run_id, self.next, p.0);
        p
    }
    fn act(&mut self, _sim: &Sim, _who: PlayerId, legal: &[Action]) -> Action {
        let (_, a) = self.peek();
        assert!(legal.contains(&a), "run {}: step {}: recorded action {a:?} is not legal", self.run_id, self.next);
        self.next += 1;
        a
    }
}

/// Builds a scripted policy by name: `random`, `greedy` or `mix`; `tanky` gives every run the
/// huge HP pool.
pub fn by_name(name: &str, tanky: bool) -> Option<Box<dyn Policy>> {
    let fixed = match name {
        "random" => Some(Style::Random),
        "greedy" => Some(Style::Greedy),
        "mix" => None,
        _ => return None,
    };
    Some(Box::new(Scripted::new(fixed, tanky)))
}
