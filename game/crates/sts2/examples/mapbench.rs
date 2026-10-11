use sts2::core::dotnet::Rng;
use sts2::core::gen::ActId;
use sts2::core::map::{generate_standard, MapParams};
fn main() {
    let t = std::time::Instant::now();
    let n = 200;
    for i in 0..n {
        let mut rng = Rng::named(i, "act_1_map");
        let p = MapParams { act: ActId::Overgrowth, ascension: 0, replace_treasure_with_elites: false, has_second_boss: false, counts_override: None, enable_pruning: true };
        std::hint::black_box(generate_standard(&mut rng, &p));
    }
    println!("{:.2} ms/map", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
}
