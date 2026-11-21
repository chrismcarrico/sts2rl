//! Whole-run smoke tests: a random agent must be able to play any seed to the end.

use sts2::core::api::{Action, Context, Sim};
use sts2::core::dotnet::Rng;
use sts2::core::gen::CharacterId;

fn play(seed: &str, ch: CharacterId, asc: u8, max_steps: usize) -> (Sim, usize, Vec<u64>) {
    sts2::init();
    let mut sim = Sim::new_run(seed, ch, asc);
    let mut rng = Rng::new(12345);
    let mut hashes = Vec::new();
    let mut steps = 0;
    while !matches!(sim.context(), Context::RunOver { .. }) {
        let legal: Vec<Action> = sim.legal_actions().to_vec();
        assert!(!legal.is_empty(), "no legal actions in {:?} (seed {seed}, step {steps})", sim.context());
        let a = legal[rng.next_int(legal.len() as i32) as usize];
        sim.step(a);
        hashes.push(sim.state_hash());
        steps += 1;
        assert!(steps < max_steps, "run did not terminate (seed {seed}), context {:?}", sim.context());
    }
    (sim, steps, hashes)
}

#[test]
fn random_runs_terminate() {
    let chars = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];
    let mut floors = 0;
    for (i, ch) in chars.iter().enumerate() {
        for s in 0..6 {
            let seed = format!("RUN{i}{s}");
            let (sim, _, _) = play(&seed, *ch, (s * 2) as u8, 200_000);
            floors += sim.g.total_floor;
        }
    }
    assert!(floors > 0);
}

#[test]
fn runs_are_deterministic() {
    let (a, n1, h1) = play("DETERMINISM", CharacterId::Ironclad, 10, 200_000);
    let (b, n2, h2) = play("DETERMINISM", CharacterId::Ironclad, 10, 200_000);
    assert_eq!(n1, n2);
    assert_eq!(h1, h2);
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
#[ignore]
fn run_report() {
    for (seed, ch) in [("REPORT1", CharacterId::Ironclad), ("REPORT2", CharacterId::Silent), ("REPORT3", CharacterId::Regent)] {
        let (sim, steps, _) = play(seed, ch, 0, 200_000);
        let run = sim.g.run();
        let rooms: Vec<String> = run.history.iter().map(|act| act.iter().map(|e| format!("{:?}", e.rooms)).collect::<Vec<_>>().join(" ")).collect();
        println!(
            "{seed}: {:?} steps={steps} floor={} act={} hp={} gold={} deck={} relics={:?}\n  acts={:?}\n  {}",
            sim.context(),
            sim.g.total_floor,
            sim.g.act_index,
            sim.g.creatures[0].hp,
            sim.g.players[0].gold,
            sim.g.players[0].deck.len(),
            sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(),
            run.acts.iter().map(|a| (a.id, a.boss, a.ancient)).collect::<Vec<_>>(),
            rooms.join("\n  ")
        );
    }
}

/// Saving and loading at arbitrary points must not change the rest of the run.
#[test]
fn save_load_round_trips_mid_run() {
    sts2::init();
    for (seed, ch) in [("SAVE1", CharacterId::Ironclad), ("SAVE2", CharacterId::Defect)] {
        let mut a = Sim::new_run(seed, ch, 5);
        let mut b = Sim::new_run(seed, ch, 5);
        let mut rng = Rng::new(7);
        let mut steps = 0;
        while !matches!(a.context(), Context::RunOver { .. }) {
            let legal: Vec<Action> = a.legal_actions().to_vec();
            let act = legal[rng.next_int(legal.len() as i32) as usize];
            a.step(act);
            if steps % 3 == 0 {
                let bytes = b.to_bytes();
                b = Sim::from_bytes(&bytes).expect("load");
                assert_eq!(b.to_bytes(), bytes, "save is not stable (seed {seed}, step {steps})");
            }
            if steps % 5 == 0 {
                b = b.clone();
            }
            b.step(act);
            assert_eq!(a.state_hash(), b.state_hash(), "diverged after save/load (seed {seed}, step {steps})");
            steps += 1;
        }
        assert!(Sim::from_bytes(b"nope").is_err());
    }
}
