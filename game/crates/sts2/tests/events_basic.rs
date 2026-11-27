//! Event framework tests against the reference events.

use sts2::core::api::{Action, Context, Sim};
use sts2::core::exec::{ChoiceItem, SelectKind};
use sts2::core::gen::{CardId, CharacterId, EventId, RelicId};
use sts2::core::run;

fn new_run(seed: &str) -> Sim {
    sts2::init();
    Sim::new_run(seed, CharacterId::Ironclad, 0)
}

#[test]
fn neow_offers_three_relics_and_grants_the_chosen_one() {
    let mut sim = new_run("NEOW1");
    assert_eq!(sim.context(), Context::Choice(SelectKind::Event));
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items.len(), 3);
    assert_eq!(req.page.as_deref(), Some("NEOW.pages.INITIAL.description"));
    let relics: Vec<RelicId> = req
        .items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { relic: Some(r), .. } => *r,
            other => panic!("unexpected item {other:?}"),
        })
        .collect();
    // Neow heals to full from 0 HP before the options appear.
    assert_eq!(sim.g.creatures[0].hp, sim.g.creatures[0].max_hp);
    sim.step(Action::Select { idx: 1 });
    assert!(sim.g.players[0].relics.iter().any(|r| r.id == relics[1]));
    // Some relics ask for a choice when picked up; answer with the first option.
    let settle = |sim: &mut Sim| {
        while sim.context() != Context::Map {
            let a = sim.legal_actions()[0];
            sim.step(a);
        }
    };
    settle(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    // Same seed, same offer.
    let mut again = new_run("NEOW1");
    let (req2, _) = again.pending_choice().unwrap();
    assert_eq!(req2.items.len(), 3);
    again.step(Action::Select { idx: 1 });
    settle(&mut again);
    assert_eq!(sim.state_hash(), again.state_hash());
}

/// Runs `id` as the current room's event, as if an unknown map point had rolled it.
fn enter_event(sim: &mut Sim, id: EventId) {
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim.debug_enter_event(id);
}

#[test]
fn wellspring_bathe_removes_a_card_and_adds_guilty() {
    let mut sim = new_run("WELL");
    enter_event(&mut sim, EventId::Wellspring);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Event));
    let deck_before = sim.g.players[0].deck.len();
    sim.step(Action::Select { idx: 1 });
    // choose the card to remove
    assert!(matches!(sim.context(), Context::Choice(_)));
    sim.step(Action::Select { idx: 0 });
    while matches!(sim.context(), Context::Choice(_)) {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    assert_eq!(sim.g.players[0].deck.len(), deck_before);
    assert!(sim.g.players[0].deck.iter().any(|c| sim.g.card(*c).id == CardId::Guilty));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn wellspring_bottle_offers_a_potion() {
    let mut sim = new_run("WELL2");
    enter_event(&mut sim, EventId::Wellspring);
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let (req, _) = sim.pending_choice().unwrap();
    assert!(matches!(req.items[0], ChoiceItem::Potion(_)));
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.players[0].potions.iter().flatten().count(), 1);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn dense_vegetation_trudge_on_costs_hp_and_gives_gold() {
    let mut sim = new_run("DENSE");
    enter_event(&mut sim, EventId::DenseVegetation);
    let (hp, gold) = (sim.g.creatures[0].hp, sim.g.players[0].gold);
    let expected = run::event::var_int(&sim.g, "Gold");
    assert!((61..100).contains(&expected));
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.creatures[0].hp, hp - 8);
    assert_eq!(sim.g.players[0].gold, gold + expected);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn dense_vegetation_rest_then_fight_enters_combat() {
    let mut sim = new_run("DENSE2");
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    // Set state before entering: a pending choice replays from the pre-root snapshot.
    sim.g.creatures[0].hp = 10;
    enter_event(&mut sim, EventId::DenseVegetation);
    sim.step(Action::Select { idx: 1 });
    // 30% of 80 max HP
    assert_eq!(sim.g.creatures[0].hp, 34);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Event));
    sim.step(Action::Select { idx: 0 });
    assert!(sim.g.combat.is_some());
}
