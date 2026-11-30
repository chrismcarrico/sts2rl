//! Plays batches of runs and records them as run logs (see the `sts2-runlog` crate).
//!
//! ```text
//! sts2-runlog run [--policy random|greedy|mix] [--augment NAME[=VALUE]]... [--runs N] [--first-seed S] [--seed-prefix P]
//!                 [--players N] [--characters all|Ironclad,Silent,...] [--ascension A|A..B]
//!                 [--max-steps N] [--max-run-secs S] [--threads N] [--name NAME] [--out DIR]
//!                 [--check] [--force]
//! sts2-runlog replay <batch-dir> [--run-id R]
//! sts2-runlog cat <batch-dir> <run-id>
//! sts2-runlog summary <batch-dir>
//! ```
//!
//! `run` writes `<out>/<name>/` (default: `runlogs/<name>` at the repository root). `--augment`
//! changes every run's setup with a test setting (`tanky`: a huge HP pool, so that weak policies
//! reach the later acts; `mix` already makes one run in eight tanky); see `augments.rs`. Run
//! documents list their augments. Run `i` plays
//! seed `<prefix><i>`; seat `k` gets character `chars[(i + 2k) % len]` and the ascension is
//! `ascensions[(i / len) % count]`, so a batch covers every pairing evenly.
//!
//! `replay` plays every recorded run's actions again and checks that it comes out the same.
//! `cat` prints one run document as indented JSON. `summary` prints a batch's totals.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use sts2::CharacterId;
use sts2_runlog::augments::AugmentSpec;
use sts2_runlog::policy::{self, Recorded, Replay};
use sts2_runlog::writer::{self, write_manifest};
use sts2_runlog::*;

struct Args {
    rest: Vec<String>,
}

impl Args {
    fn flag(&mut self, name: &str) -> bool {
        match self.rest.iter().position(|a| a == name) {
            Some(i) => {
                self.rest.remove(i);
                true
            }
            None => false,
        }
    }
    fn value(&mut self, name: &str) -> Option<String> {
        let i = self.rest.iter().position(|a| a == name)?;
        if i + 1 >= self.rest.len() {
            die(&format!("{name} needs a value"));
        }
        let v = self.rest.remove(i + 1);
        self.rest.remove(i);
        Some(v)
    }
    fn parsed<T: std::str::FromStr>(&mut self, name: &str, default: T) -> T {
        match self.value(name) {
            Some(v) => v.parse().unwrap_or_else(|_| die(&format!("bad value for {name}: {v}"))),
            None => default,
        }
    }
    fn done(self) -> Vec<String> {
        if let Some(a) = self.rest.iter().find(|a| a.starts_with("--")) {
            die(&format!("unknown option {a}"));
        }
        self.rest
    }
}

fn die(msg: &str) -> ! {
    eprintln!("sts2-runlog: {msg}");
    std::process::exit(2)
}

/// The playable characters (`CharacterId::ALL` also has `Deprived` and `RandomCharacter`).
const PLAYABLE: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];

fn parse_characters(s: &str) -> Vec<CharacterId> {
    if s == "all" {
        return PLAYABLE.to_vec();
    }
    s.split(',')
        .map(|n| PLAYABLE.iter().copied().find(|c| format!("{c:?}").eq_ignore_ascii_case(n.trim())).unwrap_or_else(|| die(&format!("unknown character {n}; one of {PLAYABLE:?}"))))
        .collect()
}

fn parse_ascensions(s: &str) -> Vec<u8> {
    let num = |x: &str| x.trim().parse::<u8>().unwrap_or_else(|_| die(&format!("bad ascension {x}")));
    match s.split_once("..") {
        Some((a, b)) => (num(a)..=num(b)).collect(),
        None => s.split(',').map(num).collect(),
    }
}

fn git_sha() -> Option<String> {
    let out = std::process::Command::new("git").args(["rev-parse", "--short", "HEAD"]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn default_out() -> PathBuf {
    // crates/sts2-runlog -> game -> repository root.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    root.canonicalize().unwrap_or(root).join("runlogs")
}

fn now_unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

fn spec_for(i: u64, prefix: &str, chars: &[CharacterId], ascs: &[u8], players: usize, max_steps: u64, max_wall: Option<Duration>) -> RunSpec {
    let n = chars.len();
    RunSpec {
        run_id: i,
        seed: format!("{prefix}{i}"),
        characters: (0..players).map(|k| chars[(i as usize + 2 * k) % n]).collect(),
        ascension: ascs[((i as usize) / n) % ascs.len()],
        max_steps,
        max_wall,
        augments: Vec::new(),
    }
}

/// Plays `ids` on `threads` workers, each with its own policy from `make`, sending results to
/// `sink`. A run that panics (an engine bug) is reported and skipped; returns the ids of those.
fn run_parallel(ids: &[u64], threads: usize, make: &(dyn Fn() -> Box<dyn Policy> + Sync), job: &(dyn Fn(u64, &mut dyn Policy) -> RunDoc + Sync), sink: &(dyn Fn(RunDoc) + Sync)) -> Vec<u64> {
    let crashed = std::sync::Mutex::new(Vec::new());
    let next = AtomicU64::new(0);
    let done = AtomicU64::new(0);
    let start = Instant::now();
    let total = ids.len() as u64;
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                let mut p = make();
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k >= total {
                        break;
                    }
                    let id = ids[k as usize];
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(id, p.as_mut()))) {
                        Ok(out) => sink(out),
                        Err(e) => {
                            let msg = e.downcast_ref::<String>().map(String::as_str).or_else(|| e.downcast_ref::<&str>().copied()).unwrap_or("?");
                            eprintln!("\nrun {id} panicked: {msg}");
                            crashed.lock().unwrap().push(id);
                            p = make();
                        }
                    }
                    let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                    if d % 10 == 0 || d == total {
                        eprint!("\r{d}/{total} runs, {:.1} runs/s   ", d as f64 / start.elapsed().as_secs_f64());
                    }
                }
            });
        }
    });
    eprintln!();
    let mut c = crashed.into_inner().unwrap();
    c.sort();
    c
}

fn cmd_run(mut a: Args, argv: Vec<String>) {
    let policy_name = a.value("--policy").unwrap_or_else(|| "mix".into());
    let mut augments: Vec<AugmentSpec> = Vec::new();
    while let Some(spec) = a.value("--augment") {
        augments.push(AugmentSpec::parse(&spec).unwrap_or_else(|e| die(&e)));
    }
    let runs: u64 = a.parsed("--runs", 100);
    let first: u64 = a.parsed("--first-seed", 0);
    let prefix = a.value("--seed-prefix").unwrap_or_else(|| "RUN".into());
    let players: usize = a.parsed("--players", 1);
    let chars = parse_characters(&a.value("--characters").unwrap_or_else(|| "all".into()));
    let ascs = parse_ascensions(&a.value("--ascension").unwrap_or_else(|| "0".into()));
    let max_steps: u64 = a.parsed("--max-steps", 40_000);
    let max_secs: f64 = a.parsed("--max-run-secs", 60.0);
    let max_wall = (max_secs > 0.0).then(|| Duration::from_secs_f64(max_secs));
    let threads: usize = a.parsed("--threads", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
    let out = a.value("--out").map(PathBuf::from).unwrap_or_else(default_out);
    let suffix: String = augments.iter().map(|a| format!("-{}", a.record().name)).collect();
    let name = a.value("--name").unwrap_or_else(|| format!("{policy_name}{suffix}-p{players}-{}", now_unix()));
    let opts = Options { check: a.flag("--check") };
    let force = a.flag("--force");
    a.done();
    if !(1..=4).contains(&players) {
        die("--players is 1..4");
    }
    if policy_name == "tanky" {
        die("tanky is not a policy: use --policy greedy --augment tanky (a huge HP pool on top of a policy)");
    }
    if policy::by_name(&policy_name).is_none() {
        die(&format!("unknown policy {policy_name}; one of random, greedy, mix"));
    }

    let dir = out.join(&name);
    let mut manifest = Manifest {
        schema_version: SCHEMA_VERSION,
        batch_id: name.clone(),
        created_unix: now_unix(),
        git_sha: git_sha(),
        command: argv,
        policy: policy_name.clone(),
        spec: BatchSpec {
            runs,
            first_seed: first,
            seed_prefix: prefix.clone(),
            players,
            characters: chars.iter().map(|c| format!("{c:?}")).collect(),
            ascensions: ascs.clone(),
            max_steps,
            max_run_secs: max_secs.max(0.0),
            augments: augments.iter().map(|a| a.spec()).collect(),
        },
        status: BatchStatus::default(),
    };
    let writer = BatchWriter::create(&dir, &manifest, force).unwrap_or_else(|e| die(&e.to_string()));
    eprintln!("writing {}", writer.dir().display());
    let tx = std::sync::Mutex::new(writer.sender());
    let ids: Vec<u64> = (first..first + runs).collect();
    let start = Instant::now();
    let crashed = run_parallel(
        &ids,
        threads,
        &|| policy::by_name(&policy_name).unwrap(),
        &|i, p| {
            let mut spec = spec_for(i, &prefix, &chars, &ascs, players, max_steps, max_wall);
            spec.augments = augments.clone();
            play(&name, &spec, p, opts)
        },
        &|doc| {
            let enc = writer::Encoded::new(doc).unwrap_or_else(|e| die(&e.to_string()));
            tx.lock().unwrap().send(enc).expect("writer gone")
        },
    );
    drop(tx);
    let written = writer.finish().unwrap_or_else(|e| die(&e.to_string()));
    if !crashed.is_empty() {
        eprintln!("{} runs panicked and were skipped: {crashed:?}", crashed.len());
    }
    manifest.status = BatchStatus { finished: true, completed: written, crashed, wall_s: start.elapsed().as_secs_f64() };
    write_manifest(&dir, &manifest).unwrap_or_else(|e| die(&e.to_string()));
    summarize(&dir);
}

fn summarize(dir: &Path) {
    let idx = writer::read_index(dir).unwrap_or_else(|e| die(&format!("{}: {e}", dir.display())));
    let n = idx.len().max(1) as f64;
    let count = |o: &str| idx.iter().filter(|r| r.summary.outcome == o).count();
    let floors: f64 = idx.iter().map(|r| r.summary.floor as f64).sum::<f64>() / n;
    let fights: u64 = idx.iter().map(|r| r.summary.combats as u64).sum();
    let size: u64 = idx.iter().filter_map(|r| std::fs::metadata(dir.join(&r.file)).ok()).map(|m| m.len()).sum();
    println!(
        "{}: {} runs, {} wins, {} defeats, {} truncated, {} stuck, avg floor {floors:.1}, {fights} fights, {:.1} MB of run files ({:.0} KB/run)",
        dir.display(),
        idx.len(),
        count("victory"),
        count("defeat"),
        count("truncated"),
        count("stuck"),
        size as f64 / 1e6,
        size as f64 / 1e3 / n
    );
}

fn cmd_replay(mut a: Args) {
    let only: Option<u64> = a.value("--run-id").map(|v| v.parse().unwrap_or_else(|_| die("bad --run-id")));
    let threads: usize = a.parsed("--threads", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
    let rest = a.done();
    let dir = PathBuf::from(rest.first().unwrap_or_else(|| die("replay needs a batch directory")));
    let manifest = writer::read_manifest(&dir).unwrap_or_else(|e| die(&e.to_string()));
    if manifest.schema_version != SCHEMA_VERSION {
        die(&format!("{} was recorded with run-log schema {}, this build writes {}: record it again to compare", dir.display(), manifest.schema_version, SCHEMA_VERSION));
    }
    let index: Vec<IndexEntry> = writer::read_index(&dir).unwrap_or_else(|e| die(&e.to_string())).into_iter().filter(|r| only.is_none_or(|o| o == r.header.run_id)).collect();
    let mut docs: HashMap<u64, RunDoc> = HashMap::new();
    for e in &index {
        let d = writer::read_doc(&dir.join(&e.file)).unwrap_or_else(|err| die(&format!("{}: {err}", e.file)));
        docs.insert(e.header.run_id, d);
    }
    // Runs whose augments replay cannot re-create (a staged fight) are skipped.
    let mut skipped = Vec::new();
    let mut recorded: HashMap<u64, Recorded> = HashMap::new();
    for (&id, d) in &docs {
        match d.header.augments.iter().map(AugmentSpec::from_record).collect::<Result<Vec<_>, _>>() {
            Ok(augments) => {
                recorded.insert(id, Recorded { policy: d.header.policy.clone(), augments, actions: d.actions.clone() });
            }
            Err(e) => skipped.push((id, e)),
        }
    }
    if !skipped.is_empty() {
        skipped.sort();
        eprintln!("skipping {} runs replay cannot set up ({})", skipped.len(), skipped[0].1);
    }
    let mut ids: Vec<u64> = recorded.keys().copied().collect();
    ids.sort();
    let chars = if manifest.spec.characters.is_empty() { PLAYABLE.to_vec() } else { parse_characters(&manifest.spec.characters.join(",")) };
    let mismatches = std::sync::Mutex::new(Vec::<String>::new());
    let ok = AtomicU64::new(0);
    let crashed = run_parallel(
        &ids,
        threads,
        // Every worker gets every run's actions; it only plays the ones it is handed.
        &|| Box::new(Replay::new(recorded.clone())),
        &|i, p| {
            let want = &docs[&i];
            // Same step count as recorded (a run cut short by the wall-clock budget stops there too).
            // The run's own seed, characters and ascension (the batch spec may not say how they
            // were chosen: the RL environment picks them at random).
            let mut spec = spec_for(i, &manifest.spec.seed_prefix, &chars, &manifest.spec.ascensions, manifest.spec.players, want.summary.steps, None);
            spec.seed = want.header.seed.clone();
            spec.characters = parse_characters(&want.header.characters.join(","));
            spec.ascension = want.header.ascension;
            play(&manifest.batch_id, &spec, p, Options::default())
        },
        &|mut got| {
            let want = &docs[&got.header.run_id];
            got.summary.wall_ms = want.summary.wall_ms;
            // What an agent thought cannot be replayed; the game must be.
            if without_policy_outputs(&got) == without_policy_outputs(want) {
                ok.fetch_add(1, Ordering::Relaxed);
            } else {
                let what = if got.summary != want.summary { "summary" } else if got.floors != want.floors { "floors" } else { "maps, actions or glossary" };
                mismatches.lock().unwrap().push(format!(
                    "run {}: {what} differ; recorded {} at floor {} (hash {}), replayed {} at floor {} (hash {})",
                    got.header.run_id, want.summary.outcome, want.summary.floor, want.summary.final_state_hash, got.summary.outcome, got.summary.floor, got.summary.final_state_hash
                ));
            }
        },
    );
    let mut bad = mismatches.into_inner().unwrap();
    bad.extend(crashed.iter().map(|id| format!("run {id}: replay panicked")));
    println!("{} of {} runs replayed identically", ok.load(Ordering::Relaxed), ids.len());
    for m in &bad {
        println!("  {m}");
    }
    if !bad.is_empty() {
        std::process::exit(1);
    }
}

/// `doc` without the policy's view of its steps (probabilities, value estimates).
fn without_policy_outputs(doc: &RunDoc) -> RunDoc {
    let mut d = doc.clone();
    for f in &mut d.floors {
        for it in &mut f.items {
            match it {
                Item::Decision(x) => x.steps.iter_mut().for_each(|s| s.policy = None),
                Item::Combat(c) => c.actions.iter_mut().for_each(|a| a.info.policy = None),
                Item::Step(s) => s.info.policy = None,
            }
        }
    }
    d
}

fn cmd_cat(a: Args) {
    let rest = a.done();
    let (Some(dir), Some(id)) = (rest.first(), rest.get(1)) else { die("cat needs a batch directory and a run id") };
    let id: u64 = id.parse().unwrap_or_else(|_| die("bad run id"));
    let doc = writer::read_doc(&Path::new(dir).join(writer::run_file(id))).unwrap_or_else(|e| die(&e.to_string()));
    println!("{}", serde_json::to_string_pretty(&doc).unwrap());
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let mut rest: Vec<String> = argv.iter().skip(1).cloned().collect();
    if rest.is_empty() {
        die("usage: sts2-runlog run [options] | replay <batch-dir> [--run-id R] | cat <batch-dir> <run-id> | summary <batch-dir>");
    }
    let cmd = rest.remove(0);
    let a = Args { rest };
    match cmd.as_str() {
        "run" => cmd_run(a, argv),
        "replay" => cmd_replay(a),
        "cat" => cmd_cat(a),
        "summary" => {
            let rest = a.done();
            summarize(Path::new(rest.first().unwrap_or_else(|| die("summary needs a batch directory"))));
        }
        _ => die(&format!("unknown command {cmd}")),
    }
}
