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
