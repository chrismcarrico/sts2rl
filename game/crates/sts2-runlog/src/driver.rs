//! Plays one run with a policy and records it.

use std::time::{Duration, Instant};

use sts2::core::invariants;
use sts2::*;

use crate::policy::Policy;
use crate::recorder::Recorder;
use crate::schema::RunDoc;

#[derive(Clone, Debug)]
pub struct RunSpec {
    pub run_id: u64,
    pub seed: String,
    pub characters: Vec<CharacterId>,
    pub ascension: u8,
    pub max_steps: u64,
    /// Wall-clock budget; the run is truncated when it runs out. Not deterministic: a replay
    /// sets `max_steps` to the recorded step count instead.
    pub max_wall: Option<Duration>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Check the state invariants after every step (slow; panics on a violation).
    pub check: bool,
}

pub fn play(batch_id: &str, spec: &RunSpec, policy: &mut dyn Policy, opts: Options) -> RunDoc {
    sts2::init();
    let start = Instant::now();
    let mut sim = if spec.characters.len() == 1 { Sim::new_run(&spec.seed, spec.characters[0], spec.ascension) } else { Sim::new_coop_run(&spec.seed, &spec.characters, spec.ascension) };
    if policy.tanky(spec.run_id) {
        sim.debug_set_player_hp(2_000_000);
    }
    policy.begin(spec.run_id);
    let mut rec = Recorder::new(batch_id, spec.run_id, &mut sim);
    let mut steps = 0u64;
    while steps < spec.max_steps {
        if steps % 64 == 0 && spec.max_wall.is_some_and(|w| start.elapsed() > w) {
            break;
        }
        if opts.check {
            if let Err(e) = invariants::check(&mut sim) {
                panic!("invariant violated: {e}\n  run={} seed={} step={steps} context={:?}", spec.run_id, spec.seed, sim.context());
            }
        }
        if matches!(sim.context(), Context::RunOver { .. }) {
            break;
        }
        let acting = sim.acting_players();
        if acting.is_empty() {
            break;
        }
        let who = policy.actor(&sim, &acting);
        let legal: Vec<Action> = sim.legal_actions_for(who).to_vec();
        if legal.is_empty() {
            break;
        }
        let a = policy.act(&sim, who, &legal);
        let out = policy.output();
        rec.before_with(&sim, who, &legal, &a, steps, out);
        sim.step_as(who, a);
        steps += 1;
        rec.after(&mut sim);
    }
    rec.finish(&sim, policy.info(), steps, start.elapsed().as_secs_f64() * 1e3)
}
