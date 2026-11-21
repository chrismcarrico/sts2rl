//! Random-agent fuzzer (every eighth run is given a huge HP pool to get through all acts): `cargo run --release -p sts2 --example fuzz -- [runs] [first-seed] [--players N]`.
//!
//! `--players N` (2 to 4) plays co-op runs instead: mixed parties, a random acting player at
//! every step, the same checks.
//!
//! Plays whole runs with uniformly random legal actions for every character and ascension,
//! checking state invariants after each step and that clone/save copies stay in lockstep.
//!
//! With `--features coverage` it also prints which classes the batch never exercised and compares
//! the exercised set with the recorded baseline that `tests/coverage_sweep.rs` relies on
//! (`tests/data/coverage_fuzz_baseline.txt`); `COVERAGE_WRITE_BASELINE=1` rewrites that file.

use sts2::core::api::{Action, Context, Sim};
use sts2::core::dotnet::Rng;
use sts2::core::gen::CharacterId;
use sts2::core::invariants;

const CHARS: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];

fn main() {
    let all: Vec<String> = std::env::args().collect();
    let players: Option<usize> = all.iter().position(|a| a == "--players").and_then(|i| all.get(i + 1)).and_then(|s| s.parse().ok());
    let args: Vec<String> = all.iter().enumerate().filter(|(i, a)| *a != "--players" && (*i == 0 || all[i - 1] != "--players")).map(|(_, a)| a.clone()).collect();
    let runs: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
    let first: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    sts2::init();
    if let Some(n) = players.filter(|n| *n > 1) {
        return coop(runs, first, n);
    }
    let start = std::time::Instant::now();
    let (mut steps, mut wins, mut floors) = (0u64, 0u64, 0u64);
    let mut truncated = 0u64;
    let mut rolling = 0u64;
    let mut max_floor = 0i32;
    for i in first..first + runs {
        let seed = format!("FUZZ{i}");
        let ch = CHARS[(i % 5) as usize];
        let asc = ((i / 5) % 11) as u8;
        let mut sim = Sim::new_run(&seed, ch, asc);
        sim.log_enabled = false;
        // A sample of runs double-executes every root that had choices (replay equivalence).
        sim.verify_replay = i % 4 == 0;
        // Every other run gets a huge HP pool so that a random agent reaches the later acts.
        let tanky = i % 8 == 7;
        // Another eighth plays a simple greedy policy with normal HP (plays every card it can, takes rewards).
        let greedy = i % 8 == 3;
        if tanky {
            sim.debug_set_player_hp(2_000_000);
        }
        // Every 16th run also drives a shadow copy through clone and save/load.
        let mut shadow = (i % 16 == 0).then(|| sim.clone());
        let mut rng = Rng::new(i as u32 ^ 0x5eed);
        let mut n = 0u64;
        let mut trail: std::collections::VecDeque<String> = std::collections::VecDeque::new();
        let trace = std::env::var("FUZZ_TRACE").is_ok();
        if trace {
            sim.log_enabled = true;
        }
        loop {
            if let Err(e) = invariants::check(&mut sim) {
                for t in &trail {
                    eprintln!("{t}");
                }
                panic!("invariant violated: {e}\n  seed={seed} character={ch:?} ascension={asc} step={n} context={:?}", sim.context());
            }
            if matches!(sim.context(), Context::RunOver { .. }) {
                break;
            }
            let legal: Vec<Action> = sim.legal_actions().to_vec();
            // Tanky runs play cards while any are playable, so that fights end in reasonable time.
            let plays: Vec<Action> = if tanky || greedy { legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. })).collect() } else { Vec::new() };
            // The greedy policy also takes what room screens offer instead of skipping.
            let takes: Vec<Action> = if greedy && matches!(sim.context(), Context::Choice(_)) {
                legal.iter().copied().filter(|a| matches!(a, Action::Select { .. } | Action::Confirm)).collect()
            } else {
                Vec::new()
            };
            let pool = if !plays.is_empty() && rng.next_int(8) != 0 {
                &plays
            } else if !takes.is_empty() && rng.next_int(6) != 0 {
                &takes
            } else {
                &legal
            };
            let a = pool[rng.next_int(pool.len() as i32) as usize];
            let ctx = sim.context();
            sim.step(a);
            if trace {
                let ev = sim.drain_events();
                trail.push_back(format!("#{n} {ctx:?} {a:?} -> {ev:?}"));
                if trail.len() > 12 {
                    trail.pop_front();
                }
            }
            if let Some(sh) = shadow.as_mut() {
                if n % 7 == 0 {
                    *sh = Sim::from_bytes(&sh.to_bytes()).expect("load");
                } else if n % 3 == 0 {
                    *sh = sh.clone();
                }
                sh.step(a);
                assert_eq!(sh.state_hash(), sim.state_hash(), "shadow diverged: seed={seed} step={n} action={a:?}");
            }
            n += 1;
            // A random agent with a huge HP pool can stall for hundreds of rounds; cut such runs short.
            if (tanky || greedy) && n >= 40_000 {
                truncated += 1;
                break;
            }
            assert!(n < 5_000_000, "run does not terminate: seed={seed} context={:?}", sim.context());
        }
        steps += n;
        // Rolling fingerprint of every run's final state: equal across processes for equal inputs.
        rolling = rolling.rotate_left(7) ^ sim.state_hash() ^ n;
        floors += sim.g.total_floor as u64;
        max_floor = max_floor.max(sim.g.total_floor);
        if sim.context() == (Context::RunOver { victory: true }) {
            wins += 1;
        }
    }
    println!("fingerprint {rolling:016x}");
    if sts2::core::coverage::enabled() {
        use sts2::core::coverage::{count, Kind};
        use sts2::core::gen::*;
        macro_rules! report {
            ($kind:expr, $id:ident, $label:literal) => {{
                let missing: Vec<String> = $id::ALL.iter().filter(|x| count($kind, **x as usize) == 0).map(|x| format!("{x:?}")).collect();
                println!("coverage {:12} {:4}/{:4} exercised; never: {}", $label, $id::ALL.len() - missing.len(), $id::ALL.len(), missing.join(" "));
            }};
        }
        report!(Kind::Card, CardId, "cards");
        report!(Kind::Power, PowerId, "powers");
        report!(Kind::Relic, RelicId, "relics");
        report!(Kind::Potion, PotionId, "potions");
        report!(Kind::Orb, OrbId, "orbs");
        report!(Kind::Enchantment, EnchantmentId, "enchantments");
        report!(Kind::Affliction, AfflictionId, "afflictions");
        report!(Kind::Monster, MonsterId, "monsters");
        report!(Kind::Encounter, EncounterId, "encounters");
        report!(Kind::Event, EventId, "events");
        baseline(runs, first);
    }
    let secs = start.elapsed().as_secs_f64();
    println!(
        "{runs} runs, {steps} steps, {wins} wins, {truncated} truncated, max floor {max_floor}, avg floor {:.1}, {:.0} runs/s, {:.2} us/step",
        floors as f64 / runs as f64,
        runs as f64 / secs,
        secs * 1e6 / steps.max(1) as f64
    );
}

/// Compares the classes this batch exercised with the recorded baseline of the coverage sweep, or
/// rewrites the baseline when `COVERAGE_WRITE_BASELINE` is set. Only called with `--features coverage`.
fn baseline(runs: u64, first: u64) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/coverage_fuzz_baseline.txt");
    let now = sts2::core::coverage::exercised_lines();
    if std::env::var("COVERAGE_WRITE_BASELINE").is_ok() {
        let header = format!(
            "# Classes exercised by `cargo run --release -p sts2 --example fuzz --features coverage -- {runs} {first}`.\n\
             # One `<kind> <Class>` per line. Read by tests/coverage_sweep.rs; rewrite with COVERAGE_WRITE_BASELINE=1.\n"
        );
        std::fs::write(path, header + &now.join("\n") + "\n").expect("write the coverage baseline");
        println!("coverage baseline written: {} classes", now.len());
        return;
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        println!("coverage baseline: {path} not found");
        return;
    };
    let recorded: Vec<&str> = text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).collect();
    let lost: Vec<&str> = recorded.iter().copied().filter(|l| !now.iter().any(|n| n == l)).collect();
    let gained = now.iter().filter(|n| !recorded.contains(&n.as_str())).count();
    println!(
        "coverage baseline: {} recorded, {} of them not exercised by this batch, {gained} exercised but not recorded{}{}",
        recorded.len(),
        lost.len(),
        if lost.is_empty() { "" } else { "; not exercised: " },
        lost.join(", ")
    );
}

/// Co-op runs of `n` players: a random acting player takes a random (mostly greedy) action at
/// every step, under the invariant checks, replay verification and clone/save shadows.
fn coop(runs: u64, first: u64, n: usize) {
    assert!((2..=4).contains(&n), "--players is 2..4");
    let start = std::time::Instant::now();
    let (mut steps, mut wins, mut floors, mut truncated) = (0u64, 0u64, 0u64, 0u64);
    let mut rolling = 0u64;
    for i in first..first + runs {
        let seed = format!("COOPFUZZ{i}");
        let party: Vec<CharacterId> = (0..n).map(|k| CHARS[((i as usize) + 2 * k) % 5]).collect();
        let asc = ((i / 5) % 11) as u8;
        let mut sim = Sim::new_coop_run(&seed, &party, asc);
        sim.log_enabled = false;
        sim.verify_replay = i % 4 == 0;
        let tanky = i % 8 == 7;
        if tanky {
            for k in 0..n {
                sim.g.creatures[k].max_hp = 2_000_000;
                sim.g.creatures[k].hp = 2_000_000;
            }
        }
        let mut shadow = (i % 16 == 0).then(|| sim.clone());
        let mut rng = Rng::new(i as u32 ^ 0xc00b);
        let mut k = 0u64;
        loop {
            if let Err(e) = invariants::check(&mut sim) {
                panic!("invariant violated: {e}\n  seed={seed} party={party:?} ascension={asc} step={k} context={:?}", sim.context());
            }
            let acting = sim.acting_players();
            if acting.is_empty() {
                break;
            }
            let who = acting[rng.next_int(acting.len() as i32) as usize];
            let legal: Vec<Action> = sim.legal_actions_for(who).to_vec();
            let takes: Vec<Action> = legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. } | Action::Select { .. } | Action::Confirm)).collect();
            let pool = if !takes.is_empty() && rng.next_int(5) != 0 { &takes } else { &legal };
            let a = pool[rng.next_int(pool.len() as i32) as usize];
            sim.step_as(who, a);
            if let Some(sh) = shadow.as_mut() {
                if k % 7 == 0 {
                    *sh = Sim::from_bytes(&sh.to_bytes()).expect("load");
                } else if k % 3 == 0 {
                    *sh = sh.clone();
                }
                sh.step_as(who, a);
                assert_eq!(sh.state_hash(), sim.state_hash(), "shadow diverged: seed={seed} step={k} action={a:?}");
            }
            k += 1;
            if k >= 40_000 {
                truncated += 1;
                break;
            }
        }
        steps += k;
        rolling = rolling.rotate_left(7) ^ sim.state_hash() ^ k;
        floors += sim.g.total_floor as u64;
        if sim.context() == (Context::RunOver { victory: true }) {
            wins += 1;
        }
    }
    println!("fingerprint {rolling:016x}");
    let secs = start.elapsed().as_secs_f64();
    println!(
        "{runs} co-op runs of {n}, {steps} steps, {wins} wins, {truncated} truncated, avg floor {:.1}, {:.0} runs/s, {:.2} us/step",
        floors as f64 / runs as f64,
        runs as f64 / secs,
        secs * 1e6 / steps.max(1) as f64
    );
}
