//! Scripted play for tests and measurements: the fuzz example's mix of random, greedy and
//! high-HP runs, with a callback at every decision.

use sts2::core::dotnet::Rng;
use sts2::*;

const CHARS: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];

/// Plays run number `i` to its end (or `max_steps`), calling `at` before every action with the
/// sim and the action about to be taken. Returns the number of steps.
pub fn play_run(i: u64, max_steps: u64, mut at: impl FnMut(&mut Sim, Action)) -> u64 {
    sts2::init();
    let mut sim = Sim::new_run(&format!("AGENT{i}"), CHARS[(i % 5) as usize], ((i / 5) % 11) as u8);
    sim.log_enabled = false;
    let tanky = i % 8 == 7;
    let greedy = i % 8 == 3;
    if tanky {
        sim.debug_set_player_hp(2_000_000);
    }
    let mut rng = Rng::new(i as u32 ^ 0x5eed);
    let mut n = 0;
    while !matches!(sim.context(), Context::RunOver { .. }) && n < max_steps {
        let legal: Vec<Action> = sim.legal_actions().to_vec();
        let plays: Vec<Action> = if tanky || greedy { legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. })).collect() } else { Vec::new() };
        let takes: Vec<Action> = if greedy && matches!(sim.context(), Context::Choice(_)) { legal.iter().copied().filter(|a| matches!(a, Action::Select { .. } | Action::Confirm)).collect() } else { Vec::new() };
        let pool = if !plays.is_empty() && rng.next_int(8) != 0 {
            &plays
        } else if !takes.is_empty() && rng.next_int(6) != 0 {
            &takes
        } else {
            &legal
        };
        let a = pool[rng.next_int(pool.len() as i32) as usize];
        at(&mut sim, a);
        sim.step(a);
        n += 1;
    }
    n
}
