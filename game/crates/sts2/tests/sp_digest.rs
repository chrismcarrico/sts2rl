//! Single-player behaviour digest: a fixed batch of runs (every character, random, greedy and
//! high-HP greedy policies) is played and, at every step, the legal actions, the event log and a projection of
//! the observable state are folded into a hash. The hashes are recorded in
//! `tests/data/sp_digest.txt`; this test fails if any run diverges from the recording.
//!
//! The projection reads gameplay values only (HP, block, powers, piles, relics, potions, gold,
//! energy, RNG counters, ...), never the in-memory layout, so the engine's data model can change
//! (multiplayer refactor) while single-player behaviour is proven unchanged.
//!
//! `SP_DIGEST_WRITE=1 cargo test -p sts2 --test sp_digest` rewrites the recording.

use std::fmt::Write as _;

use sts2::core::api::{Action, Context, Sim};
use sts2::core::dotnet::Rng;
use sts2::core::gen::CharacterId;

const CHARS: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];
const SEEDS_PER_CHAR: u64 = 8;
const MAX_STEPS: u64 = 4000;
/// A checkpoint hash is recorded every this many steps, to locate a divergence.
const CHECKPOINT: u64 = 250;
const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/sp_digest.txt");

struct Fnv(u64);
impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn feed(&mut self, s: &str) {
        for b in s.bytes() {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.0 ^= 0xff;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

fn rng_line(out: &mut String, r: &Rng) {
    let _ = write!(out, "{}:{},", r.seed(), r.counter());
}

/// The observable state, independent of how the engine stores it.
fn project(sim: &Sim) -> String {
    let g = &sim.g;
    let mut s = String::new();
    let _ = write!(s, "ctx={:?};act={};floor={};lost={};", sim.context(), g.act_index, g.total_floor, g.lost);
    for r in &g.rngs {
        rng_line(&mut s, r);
    }
    for r in &g.players[0].rngs {
        rng_line(&mut s, r);
    }
    let p = &g.players[0];
    let _ = write!(s, ";gold={};maxe={};orbslots={};", p.gold, p.max_energy, p.base_orb_slots);
    s.push_str("relics=");
    for r in &p.relics {
        let _ = write!(s, "{:?}/{}/{}/{}/{:?},", r.id, r.stack_count, r.is_wax, r.is_melted, r.state);
    }
    s.push_str(";potions=");
    for slot in &p.potions {
        let _ = write!(s, "{:?},", slot.as_ref().map(|x| x.id));
    }
    let card = |s: &mut String, uid: &sts2::core::state::CardUid| {
        let c = &g.cards[uid.0 as usize];
        let _ = write!(s, "{:?}+{}/{:?},", c.id, c.upgrade, c.enchant.as_ref().map(|e| e.id));
    };
    s.push_str(";deck=");
    for u in &p.deck {
        card(&mut s, u);
    }
    for (i, cr) in g.creatures.iter().enumerate() {
        if !cr.in_combat && i != 0 {
            continue;
        }
        let _ = write!(s, ";cr{i}={}/{}/{}/{}/{}/{:?}", cr.hp, cr.max_hp, cr.block, cr.is_player, cr.is_pet, cr.monster.as_ref().map(|m| (m.id, m.next_move)));
    }
    if let Some(c) = g.combat.as_deref() {
        let _ = write!(s, ";round={};turn={};side={:?};energy={};stars={};", c.round, c.turn_number, c.side, c.pcs[0].energy, c.pcs[0].stars);
        for (name, pile) in [("hand", &c.pcs[0].hand), ("draw", &c.pcs[0].draw), ("discard", &c.pcs[0].discard), ("exhaust", &c.pcs[0].exhaust), ("play", &c.pcs[0].play)] {
            let _ = write!(s, "{name}=");
            for u in pile {
                card(&mut s, u);
            }
            s.push(';');
        }
        s.push_str("orbs=");
        for o in &c.pcs[0].orbs {
            let _ = write!(s, "{:?}/{:?},", o.id, o.value);
        }
        let _ = write!(s, ";cap={};pets={:?};allies={:?};enemies={:?};powers=", c.pcs[0].orb_capacity, c.pcs[0].pets, c.allies, c.enemies);
        for pw in c.powers.iter().filter(|p| p.attached) {
            let _ = write!(s, "{:?}@{:?}={},", pw.id, pw.owner, pw.amount);
        }
    }
    if let Some((req, partial)) = sim.pending_choice() {
        let _ = write!(s, ";choice={:?}/{}/{}/{}/{:?}", req.kind, req.min, req.max, req.cards.len() + req.option_count as usize, partial);
    }
    s
}

/// Plays one run and returns its step count and checkpoint hashes (the last one covers the whole run).
fn play(ch: CharacterId, seed_n: u64, policy: u8) -> (u64, Vec<u64>) {
    // 0 random, 1 greedy, 2 greedy with a huge HP pool (reaches the later acts).
    let greedy = policy != 0;
    let seed = format!("SPD{seed_n}");
    let asc = (seed_n % 11) as u8;
    let mut sim = Sim::new_run(&seed, ch, asc);
    sim.log_enabled = true;
    if policy == 2 {
        sim.debug_set_player_hp(2_000_000);
    }
    let mut rng = Rng::new((seed_n as u32).wrapping_mul(2654435761) ^ policy as u32);
    let mut h = Fnv::new();
    let mut checkpoints = Vec::new();
    let mut n = 0u64;
    // `SP_DIGEST_DUMP=<dir>` with `SP_DIGEST_ONLY=<Character SPDn policy>` writes every fed line of
    // that run to `<dir>/<run>.txt`, to locate a divergence by diffing two builds.
    let name = format!("{ch:?} SPD{seed_n} {}", ["random", "greedy", "tanky"][policy as usize]);
    let mut dump = match (std::env::var("SP_DIGEST_DUMP"), std::env::var("SP_DIGEST_ONLY")) {
        (Ok(dir), Ok(only)) if only == name => Some(std::fs::File::create(format!("{dir}/{}.txt", name.replace(' ', "_"))).expect("dump file")),
        _ => None,
    };
    let mut feed = |h: &mut Fnv, line: &str| {
        h.feed(line);
        if let Some(f) = dump.as_mut() {
            use std::io::Write;
            let _ = writeln!(f, "{line}");
        }
    };
    loop {
        feed(&mut h, &project(&sim));
        if matches!(sim.context(), Context::RunOver { .. }) || n >= MAX_STEPS {
            break;
        }
        let legal: Vec<Action> = sim.legal_actions().to_vec();
        feed(&mut h, &format!("{legal:?}"));
        let plays: Vec<Action> = if greedy { legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. })).collect() } else { Vec::new() };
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
        sim.step(a);
        feed(&mut h, &format!("{a:?} -> {:?}", sim.drain_events()));
        n += 1;
        if n % CHECKPOINT == 0 {
            checkpoints.push(h.0);
        }
    }
    checkpoints.push(h.0);
    (n, checkpoints)
}

fn lines() -> Vec<String> {
    let mut out = Vec::new();
    for (ci, ch) in CHARS.iter().enumerate() {
        for k in 0..SEEDS_PER_CHAR {
            let seed_n = ci as u64 * SEEDS_PER_CHAR + k;
            for policy in 0..3u8 {
                let (n, cps) = play(*ch, seed_n, policy);
                let cps: Vec<String> = cps.iter().map(|h| format!("{h:016x}")).collect();
                out.push(format!("{ch:?} SPD{seed_n} {} {n} {}", ["random", "greedy", "tanky"][policy as usize], cps.join(" ")));
            }
        }
    }
    out
}

#[test]
fn single_player_digest_is_unchanged() {
    sts2::init();
    let got = lines();
    if std::env::var("SP_DIGEST_WRITE").is_ok() {
        std::fs::write(DATA, got.join("\n") + "\n").expect("write digest");
        return;
    }
    let want = std::fs::read_to_string(DATA).expect("tests/data/sp_digest.txt missing: run with SP_DIGEST_WRITE=1");
    let want: Vec<&str> = want.lines().collect();
    assert_eq!(want.len(), got.len(), "digest batch size changed");
    let mut bad = Vec::new();
    for (w, g) in want.iter().zip(&got) {
        if *w != g {
            // Name the first checkpoint that differs.
            let (wf, gf): (Vec<&str>, Vec<&str>) = (w.split(' ').collect(), g.split(' ').collect());
            let first = (4..wf.len().max(gf.len())).find(|&i| wf.get(i) != gf.get(i)).unwrap_or(4);
            bad.push(format!("{} {} {}: diverges before step {} (recorded {} steps, now {})", wf[0], wf[1], wf[2], (first - 3) as u64 * CHECKPOINT, wf[3], gf[3]));
        }
    }
    assert!(bad.is_empty(), "single-player behaviour changed:\n{}", bad.join("\n"));
}
