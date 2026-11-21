//! Prints every card / relic / power / potion description as the TUI formats it
//! (`cargo run -p sts2-tui --example dump_text [filter]`), for eyeballing the formatter.

use sts2::*;
use sts2_tui::{fmt, text};

fn main() {
    sts2::init();
    let filter = std::env::args().nth(1).unwrap_or_default().to_lowercase();
    let show = |kind: &str, name: String, body: String| {
        let line = format!("[{kind}] {name}: {}", body.replace('\n', " / "));
        if filter.is_empty() || line.to_lowercase().contains(&filter) {
            println!("{line}");
        }
    };
    for &id in CardId::ALL.iter() {
        for up in 0..=id.def().max_upgrade.min(1) {
            let mut spec = SandboxSpec::new("DUMP", CharacterId::Ironclad);
            spec.deck = Some(vec![(id, up)]);
            let sim = Sim::sandbox(&spec);
            let uid = sim.g.players[0].deck[0];
            show("card", format!("{} ({})", text::card_name(&sim.g, uid), text::card_cost(&sim.g, uid)), fmt::plain_text(&text::card_desc(&sim.g, uid, None)));
        }
    }
    let sim = Sim::sandbox(&SandboxSpec::new("DUMP", CharacterId::Ironclad));
    for &id in RelicId::ALL.iter() {
        show("relic", text::relic_name(id), fmt::plain_text(&text::relic_desc(&sim.g, id)));
    }
    for &id in PotionId::ALL.iter() {
        show("potion", text::potion_name(id), fmt::plain_text(&text::potion_desc(&sim.g, id)));
    }
    for &id in PowerId::ALL.iter() {
        show("power", text::power_name(id), fmt::plain_text(&text::power_desc_static(id)));
    }
}
