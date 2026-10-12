//! Engine additions made for the terminal UI: structured cell options, event string vars and
//! display-only log data. None of them may change what the game does.

use sts2::core::api::{Action, Context, SandboxCombat, SandboxSpec, Sim};
use sts2::core::exec::{ChoiceItem, LogEvent, SelectKind};
use sts2::core::gen::{CardId, CharacterId, EventId, MonsterId, OrbId};
use sts2::core::run::event;

fn at_map(seed: &str, ch: CharacterId) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, ch, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim
}

#[test]
fn crystal_sphere_offers_cells_as_structured_items() {
    let mut sim = at_map("TUICELL", CharacterId::Ironclad);
    sim.debug_enter_event(EventId::CrystalSphere);
    // String vars are display data next to the numeric ones.
    assert_eq!(event::str_var(&sim.g, "CurseTitle"), Some(CardId::Debt.title()));
    assert!(event::str_var(&sim.g, "NoSuchVar").is_none());
    sim.step(Action::Select { idx: 1 }); // Payment Plan: six divinations
    let mut clicks = 0;
    while let Some((req, _)) = sim.pending_choice().filter(|(r, _)| r.kind == SelectKind::Options) {
        assert!(req.page.as_deref().unwrap().starts_with("CRYSTAL_SPHERE.minigame|"));
        // Option 0 switches the tool; every other option is one fogged cell, in column-major order.
        assert!(matches!(req.items[0], ChoiceItem::Text(_)));
        let cells: Vec<(u8, u8)> = req.items[1..]
            .iter()
            .map(|i| match i {
                ChoiceItem::Cell { x, y } => (*x, *y),
                other => panic!("unexpected item {other:?}"),
            })
            .collect();
        assert_eq!(cells.len() + 1, req.option_count as usize);
        assert!(cells.windows(2).all(|w| w[0] < w[1]), "cells are not in cells[x, y] order");
        assert!(cells.iter().all(|(x, y)| *x < 11 && *y < 11));
        // The fog of the page's board is exactly the offered cells.
        let board: Vec<Vec<char>> = req.page.as_deref().unwrap().rsplit('|').next().unwrap().split('/').map(|r| r.chars().collect()).collect();
        let fog = board.iter().flatten().filter(|c| **c == '#').count();
        assert_eq!(fog, cells.len());
        assert!(cells.iter().all(|(x, y)| board[*y as usize][*x as usize] == '#'));
        let idx = req.items.len() as u16 / 2;
        sim.step(Action::Select { idx });
        clicks += 1;
        assert!(clicks <= 6, "the minigame does not end");
    }
    assert_eq!(clicks, 6);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
}

#[test]
fn string_vars_do_not_change_the_game() {
    // Setting a string var touches nothing but the var list.
    let mut sim = at_map("TUISTR", CharacterId::Silent);
    sim.debug_enter_event(EventId::CrystalSphere);
    let mut other = sim.clone();
    other.with_cx(|cx| {
        event::set_str_var(cx.g, "Extra", "text");
        event::set_str_var(cx.g, "Extra", "@events:CRYSTAL_SPHERE.title");
        Ok(())
    });
    assert_eq!(event::str_var(&other.g, "Extra"), Some("@events:CRYSTAL_SPHERE.title"));
    let ev = |s: &Sim| s.g.run().event.clone().unwrap();
    let (mut a, b) = (ev(&other), ev(&sim));
    a.str_vars.retain(|(k, _)| k != "Extra");
    assert_eq!(a, b);
    // Saves carry them.
    let loaded = Sim::from_bytes(&other.to_bytes()).unwrap();
    assert_eq!(event::str_var(&loaded.g, "Extra"), Some("@events:CRYSTAL_SPHERE.title"));
    assert_eq!(loaded.state_hash(), other.state_hash());
}

#[test]
fn log_names_creatures_and_orbs() {
    sts2::init();
    let mut spec = SandboxSpec::new("TUILOG", CharacterId::Defect);
    spec.deck = Some(vec![(CardId::Zap, 0); 5]);
    let mut sim = Sim::sandbox(&spec);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let enemy = sim.g.combat().enemies[0];
    let ev = sim.drain_events();
    // Creatures that are added through `CreatureCmd.Add` say what they are.
    for e in &ev {
        if let LogEvent::CreatureAdded { creature, monster } = e {
            assert_eq!(*monster, sim.g.creature(*creature).monster_id());
            if *creature == enemy {
                assert_eq!(*monster, Some(MonsterId::BigDummy));
            }
        }
    }
    let slots = sim.g.combat().orb_capacity as usize;
    assert!(slots >= 1);
    let before = sim.g.combat().orbs.len();
    for _ in 0..slots - before + 1 {
        let a = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::PlayCard { .. })).expect("a playable Zap");
        sim.step(a);
    }
    let ev = sim.drain_events();
    let channeled = ev.iter().filter(|e| matches!(e, LogEvent::OrbChanneled { orb: OrbId::LightningOrb })).count();
    assert_eq!(channeled, slots - before + 1);
    // The last Zap found the slots full: the first orb was evoked to make room.
    assert!(ev.iter().any(|e| matches!(e, LogEvent::OrbEvoked { .. })), "{ev:?}");
}
