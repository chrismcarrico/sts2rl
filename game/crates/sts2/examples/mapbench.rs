use sts2::core::dotnet::Rng;
use sts2::core::gen::ActId;
use sts2::core::map::{generate_standard, MapParams};
fn main() {
    if std::env::var("BENCH_PROF").is_ok() {
        let pid = std::process::id().to_string();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(7));
            let _ = std::process::Command::new("kill").args(["-USR1", &pid]).status();
        });
    }
    let n: u32 = std::env::var("MAPS").ok().and_then(|s| s.parse().ok()).unwrap_or(200);
    let t = std::time::Instant::now();
    for i in 0..n {
        let mut rng = Rng::named(i, "act_1_map");
        let p = MapParams { act: ActId::Overgrowth, ascension: 0, replace_treasure_with_elites: false, has_second_boss: false, counts_override: None, enable_pruning: true };
        std::hint::black_box(generate_standard(&mut rng, &p));
    }
    println!("{:.2} ms/map", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
}
