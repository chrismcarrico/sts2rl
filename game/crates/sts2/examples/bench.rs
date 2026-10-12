//! Micro-benchmarks: `cargo run --release -p sts2 --example bench`.
//! Combat stepping (random policy), state clone/snapshot, and whole runs.

use sts2::core::api::{Action, Context, SandboxCombat, SandboxSpec, Sim};
use sts2::core::dotnet::Rng;
use sts2::core::gen::{CharacterId, EncounterId};
use std::time::Instant;

fn main() {
    sts2::init();
    // Poor man's profiler support: with BENCH_PROF set, signal ourselves periodically so that a
    // debugger running this binary can print a backtrace at each stop.
    if std::env::var("BENCH_PROF").is_ok() {
        let pid = std::process::id().to_string();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(7));
            let _ = std::process::Command::new("kill").args(["-USR1", &pid]).status();
        });
    }
    // ---- combat steps
    let encounters = [EncounterId::NibbitsNormal, EncounterId::SlimesNormal, EncounterId::CultistsNormal, EncounterId::ByrdonisElite];
    let chars = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];
    let mut rng = Rng::new(99);
    let (mut steps, mut combats) = (0u64, 0u64);
    let mut sample: Option<Sim> = None;
    let (mut t_legal, mut t_end, mut t_other, mut n_end) = (0u64, 0u64, 0u64, 0u64);
    let mut durations: Vec<u32> = Vec::new();
    let t = Instant::now();
    let combats_n: u32 = std::env::var("BENCH_COMBATS").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    for i in 0..combats_n {
        let mut spec = SandboxSpec::new(&format!("B{i}"), chars[(i % 5) as usize]);
        spec.max_hp = Some(300);
        let mut sim = Sim::sandbox(&spec);
        sim.log_enabled = false;
        sim.start_combat(SandboxCombat::Encounter(encounters[(i % 4) as usize]));
        let mut n = 0;
        while matches!(sim.context(), Context::CombatPlay | Context::Choice(_)) && n < 400 {
            let t0 = Instant::now();
            let legal = sim.legal_actions();
            let a: Action = legal[rng.next_int(legal.len() as i32) as usize];
            t_legal += t0.elapsed().as_nanos() as u64;
            let t1 = Instant::now();
            sim.step(a);
            let d = t1.elapsed().as_nanos() as u64;
            durations.push(d as u32);
            match a {
                Action::EndTurn => {
                    t_end += d;
                    n_end += 1;
                }
                _ => t_other += d,
            }
            n += 1;
            if i == 7 && n == 20 {
                sample = Some(sim.clone());
            }
        }
        steps += n;
        combats += 1;
    }
    let dt = t.elapsed().as_secs_f64();
    println!("combat: {combats} combats, {steps} steps, {:.2} us/step, {:.0} steps/s", dt * 1e6 / steps as f64, steps as f64 / dt);

    println!(
        "  legal_actions {:.2} us/step, EndTurn {:.2} us each ({} of them), other actions {:.2} us each",
        t_legal as f64 / 1e3 / steps as f64,
        t_end as f64 / 1e3 / n_end.max(1) as f64,
        n_end,
        t_other as f64 / 1e3 / (steps - n_end).max(1) as f64
    );

    durations.sort_unstable();
    println!(
        "  step() alone: mean {:.2} us, median {:.2} us, p90 {:.2} us (the first line also counts legal_actions and combat setup)",
        (t_end + t_other) as f64 / 1e3 / steps as f64,
        durations[durations.len() / 2] as f64 / 1e3,
        durations[durations.len() * 9 / 10] as f64 / 1e3
    );

    // ---- clone
    let sim = sample.expect("sample state");
    let t = Instant::now();
    let n = 200_000;
    let mut dst = sim.clone();
    for _ in 0..n {
        dst.g.clone_from(&sim.g);
        std::hint::black_box(&dst);
    }
    println!("clone_from (mid-combat game): {:.3} us", t.elapsed().as_secs_f64() * 1e6 / n as f64);
    let t = Instant::now();
    for _ in 0..n {
        std::hint::black_box(sim.clone());
    }
    println!("clone (mid-combat sim): {:.3} us", t.elapsed().as_secs_f64() * 1e6 / n as f64);

    // ---- whole runs
    let t = Instant::now();
    let runs = 300u32;
    let mut rsteps = 0u64;
    for i in 0..runs {
        let mut sim = Sim::new_run(&format!("R{i}"), chars[(i % 5) as usize], (i % 11) as u8);
        sim.log_enabled = false;
        while !matches!(sim.context(), Context::RunOver { .. }) {
            let legal = sim.legal_actions();
            let a: Action = legal[rng.next_int(legal.len() as i32) as usize];
            sim.step(a);
            rsteps += 1;
        }
    }
    let dt = t.elapsed().as_secs_f64();
    println!("runs: {runs} runs, {rsteps} steps, {:.0} runs/s, {:.2} us/step", runs as f64 / dt, dt * 1e6 / rsteps as f64);
}
