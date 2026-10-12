//! Run-layer behaviours that span several classes.

use sts2::core::api::{Action, Context, Sim};
use sts2::core::exec::{ChoiceItem, SelectKind};
use sts2::core::gen::{CardId, CharacterId, EnchantmentId, RelicId};
use sts2::core::run;
use sts2::core::run::types::{CardCreationOptions, CardCreationSource, Reward};
use sts2::core::state::CardUid;

fn at_map(seed: &str) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, CharacterId::Ironclad, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim.g.player.relics.clear();
    for p in sim.g.player.potions.iter_mut() {
        *p = None;
    }
    sim
}

fn nimble(sim: &Sim, c: CardUid) -> Option<i32> {
    sim.g.card(c).enchant.as_ref().filter(|e| e.id == EnchantmentId::Nimble).map(|e| e.amount)
}

/// `CardReward.OnRelicObtained`: a relic taken from a rewards screen modifies the card reward
/// that is still on that screen.
#[test]
fn relic_taken_from_rewards_modifies_the_card_reward_still_on_offer() {
    let mut sim = at_map("ONRELIC");
    let pool = vec![CardId::ShrugItOff, CardId::Anger, CardId::TrueGrit];
    let options = CardCreationOptions::for_non_combat_with_default_odds_custom(pool);
    sim.debug_offer_rewards(vec![Reward::relic(RelicId::FresnelLens), Reward::cards(options, 3)]);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let cards = |sim: &Sim| -> Vec<CardUid> {
        let (req, _) = sim.pending_choice().unwrap();
        req.items.iter().find_map(|i| if let ChoiceItem::CardPack(c) = i { Some(c.clone()) } else { None }).unwrap()
    };
    assert!(cards(&sim).iter().all(|c| nimble(&sim, *c).is_none()));
    let relic_idx = sim.pending_choice().unwrap().0.items.iter().position(|i| *i == ChoiceItem::Relic(RelicId::FresnelLens)).unwrap();
    sim.step(Action::Select { idx: relic_idx as u16 });
    let after = cards(&sim);
    assert_eq!(after.len(), 3);
    for c in after {
        let expect = sim.g.card(c).def().gains_block.then_some(2);
        assert_eq!(nimble(&sim, c), expect, "{:?}", sim.g.card(c).id);
    }
    let _ = (run::has_event_pet(&sim.g), CardCreationSource::Other);
}

/// A player who dies in the middle of an event gets no further page: the run is over.
#[test]
fn dying_during_an_event_ends_the_run() {
    use sts2::core::gen::EventId;
    let mut sim = at_map("DEADEVENT");
    sim.g.creatures[0].hp = 5;
    sim.debug_enter_event(EventId::DenseVegetation);
    // Trudge on: 8 unblockable damage.
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.context(), Context::RunOver { victory: false });
    assert!(sim.legal_actions().is_empty());
}

/// The potion belt works on room screens: drinking and discarding while rewards are on offer,
/// and a Foul Potion thrown in a real merchant room pays 100 gold.
#[test]
fn potion_belt_is_usable_on_room_screens() {
    use sts2::core::api::add_potion_silently;
    use sts2::core::gen::PotionId;
    use sts2::core::map::MapPointType;
    let mut sim = at_map("BELT");
    assert!(add_potion_silently(&mut sim.g, PotionId::BloodPotion));
    assert!(add_potion_silently(&mut sim.g, PotionId::BlockPotion));
    sim.g.creatures[0].hp = 10;
    sim.debug_offer_rewards(vec![Reward::gold(5), Reward::gold(7)]);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let legal = sim.legal_actions().to_vec();
    // Blood Potion (any time) can be drunk; Block Potion (combat only) can only be discarded.
    let drink = legal.iter().copied().find(|a| matches!(a, Action::UsePotion { slot: 0, .. })).expect("drink");
    assert!(!legal.iter().any(|a| matches!(a, Action::UsePotion { slot: 1, .. })));
    assert!(legal.contains(&Action::DiscardPotion { slot: 1 }));
    sim.step(drink);
    assert_eq!(sim.g.creatures[0].hp, 10 + 16, "20% of 80 max HP");
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    sim.step(Action::DiscardPotion { slot: 1 });
    assert!(sim.g.player.potions.iter().all(|p| p.is_none()));
    // The screen is still there and still works.
    let gold = sim.g.player.gold;
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.player.gold, gold + 5);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);

    // Foul Potion in a merchant room.
    assert!(add_potion_silently(&mut sim.g, PotionId::FoulPotion));
    let next = run::travelable_coords(&sim.g);
    {
        let map = sim.g.run_mut().map.as_mut().unwrap();
        for c in &next {
            let p = map.get_point(c.col, c.row).unwrap();
            map.points[p as usize].ty = MapPointType::Shop;
        }
    }
    sim.step(Action::Travel { col: next[0].col as i8, row: next[0].row as i8 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
    let gold = sim.g.player.gold;
    let throw = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { .. })).expect("foul potion usable in a shop");
    sim.step(throw);
    assert_eq!(sim.g.player.gold, gold + 100);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
}
