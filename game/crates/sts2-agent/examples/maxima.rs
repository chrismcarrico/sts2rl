//! Prints the largest sizes seen over scripted runs, for setting the layout's caps:
//! `cargo run --release -p sts2-agent --example maxima -- [runs]`.

use sts2::Action;
use sts2_agent::{observe, play};

fn main() {
    let runs: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
    let mut m = [0usize; 12];
    let names = ["hand", "cards", "powers", "enemies", "enemy_powers", "allies", "orbs", "relics", "potions", "options", "map_rows", "intents"];
    let (mut steps, mut select_max, mut travel_dup) = (0u64, 0usize, 0u64);
    let skip_tanky = std::env::var("NO_TANKY").is_ok();
    for i in 0..runs {
        if skip_tanky && i % 8 == 7 {
            continue;
        }
        steps += play::play_run(i, 40_000, |sim, _| {
            let o = observe(sim);
            let v = [
                o.hand.len(),
                o.cards.len(),
                o.powers.len(),
                o.enemies.len(),
                o.enemies.iter().map(|e| e.powers.len()).sum(),
                o.allies.len(),
                o.orbs.len(),
                o.relics.len(),
                o.potions.len(),
                o.choice.as_ref().map_or(0, |c| c.options.len()),
                o.map.as_ref().map_or(0, |m| m.rows),
                o.enemies.iter().map(|e| e.intents.len()).max().unwrap_or(0),
            ];
            for (a, b) in m.iter_mut().zip(v) {
                *a = (*a).max(b);
            }
            let legal = sim.legal_actions().to_vec();
            let mut cols = Vec::new();
            for a in legal {
                match a {
                    Action::Select { idx } => select_max = select_max.max(idx as usize + 1),
                    Action::Travel { col, .. } => {
                        if cols.contains(&col) {
                            travel_dup += 1;
                        }
                        cols.push(col);
                    }
                    _ => {}
                }
            }
        });
    }
    for (n, v) in names.iter().zip(m) {
        println!("{n:14} {v}");
    }
    println!("selectable options {select_max}; travel targets sharing a column {travel_dup}; {runs} runs, {steps} steps");
}
