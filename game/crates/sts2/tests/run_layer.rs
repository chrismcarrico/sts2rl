//! Run-layer behaviours that span several classes.

use sts2::core::state::PlayerId;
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
    sim.g.players[0].relics.clear();
    for p in sim.g.players[0].potions.iter_mut() {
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
    let _ = (run::has_event_pet(&sim.g, PlayerId::P0), CardCreationSource::Other);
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
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::BloodPotion));
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::BlockPotion));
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
    assert!(sim.g.players[0].potions.iter().all(|p| p.is_none()));
    // The screen is still there and still works.
    let gold = sim.g.players[0].gold;
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.players[0].gold, gold + 5);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);

    // Foul Potion in a merchant room.
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::FoulPotion));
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
    let gold = sim.g.players[0].gold;
    let throw = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { .. })).expect("foul potion usable in a shop");
    sim.step(throw);
    assert_eq!(sim.g.players[0].gold, gold + 100);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
}

/// Events that lock the belt (`CanRemovePotions = false`) allow neither drinking nor discarding.
#[test]
fn locked_belt_offers_no_potion_actions() {
    use sts2::core::api::add_potion_silently;
    use sts2::core::gen::PotionId;
    let mut sim = at_map("LOCKED");
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::BloodPotion));
    sim.g.players[0].can_remove_potions = false;
    sim.debug_offer_rewards(vec![Reward::gold(5)]);
    assert!(!sim.legal_actions().iter().any(|a| matches!(a, Action::UsePotion { .. } | Action::DiscardPotion { .. })));
}

/// `Hook.ModifyShuffleOrder` runs while the old draw-pile cards are still in the draw pile, so a
/// Perfect Fit card that was in the draw pile ends up on top after Reboot's shuffle.
#[test]
fn perfect_fit_in_the_draw_pile_goes_on_top_of_a_mid_combat_shuffle() {
    use sts2::core::api::{SandboxCombat, SandboxSpec};
    use sts2::core::cmd::card as card_cmd;
    use sts2::core::dotnet::Dec;
    use sts2::core::gen::MonsterId;
    use sts2::core::types::PileType;
    sts2::init();
    let mut checked = 0;
    for i in 0..40 {
        let mut spec = SandboxSpec::new(&format!("PFIT{i}"), CharacterId::Defect);
        let mut deck = vec![(CardId::Reboot, 0u8)];
        deck.extend(vec![(CardId::StrikeDefect, 0u8); 9]);
        spec.deck = Some(deck);
        spec.relics = Some(vec![]);
        let mut sim = Sim::sandbox(&spec);
        let marked = sim.g.players[0].deck[5];
        card_cmd::enchant(&mut sim.g, EnchantmentId::PerfectFit, marked, Dec::from_i32(1));
        sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
        let cb = sim.g.combat();
        let is_marked = |c: &CardUid| sim.g.card(*c).enchant.as_ref().is_some_and(|e| e.id == EnchantmentId::PerfectFit);
        let reboot = cb.pcs[0].hand.iter().position(|c| sim.g.card(*c).id == CardId::Reboot);
        // Only the interesting layout: Reboot in hand, the marked card waiting in the draw pile.
        let (Some(reboot), true) = (reboot, cb.pcs[0].draw.iter().any(is_marked)) else { continue };
        sim.step(Action::PlayCard { hand: reboot as u8, target: None });
        let cb = sim.g.combat();
        assert!(cb.pcs[0].pile(PileType::Hand).iter().any(|c| sim.g.card(*c).enchant.as_ref().is_some_and(|e| e.id == EnchantmentId::PerfectFit)), "seed PFIT{i}: Perfect Fit card was not drawn first");
        checked += 1;
    }
    assert!(checked >= 5, "only {checked} seeds had the layout");
}

/// A card reward that was opened and closed has unsubscribed: a relic taken afterwards leaves its cards alone.
#[test]
fn card_reward_opened_once_no_longer_reacts_to_new_relics() {
    let mut sim = at_map("ONRELIC2");
    let pool = vec![CardId::ShrugItOff, CardId::Anger, CardId::TrueGrit];
    let options = CardCreationOptions::for_non_combat_with_default_odds_custom(pool);
    sim.debug_offer_rewards(vec![Reward::relic(RelicId::FresnelLens), Reward::cards(options, 3)]);
    let pack = |sim: &Sim| -> (usize, Vec<CardUid>) {
        let (req, _) = sim.pending_choice().unwrap();
        req.items.iter().enumerate().find_map(|(i, it)| if let ChoiceItem::CardPack(c) = it { Some((i, c.clone())) } else { None }).unwrap()
    };
    // Open the card reward and skip it.
    let (idx, _) = pack(&sim);
    sim.step(Action::Select { idx: idx as u16 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::CardReward));
    let (req, _) = sim.pending_choice().unwrap();
    let skip = req.items.iter().position(|i| matches!(i, ChoiceItem::CardRewardAlt(_))).expect("skip alternative");
    sim.step(Action::Select { idx: skip as u16 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    // Now take the relic: the cards stay as they were.
    let relic_idx = sim.pending_choice().unwrap().0.items.iter().position(|i| *i == ChoiceItem::Relic(RelicId::FresnelLens)).unwrap();
    sim.step(Action::Select { idx: relic_idx as u16 });
    let (_, cards) = pack(&sim);
    assert!(cards.iter().all(|c| nimble(&sim, *c).is_none()));
}

/// A pick in an unconfirmed multi-pick selection can be undone.
#[test]
fn multi_pick_selection_can_be_deselected() {
    use sts2::core::api::{add_potion_silently, SandboxCombat, SandboxSpec};
    use sts2::core::gen::{MonsterId, PotionId};
    sts2::init();
    let mut spec = SandboxSpec::new("DESEL", CharacterId::Ironclad);
    spec.deck = Some(vec![(CardId::StrikeIronclad, 0); 5]);
    spec.relics = Some(vec![]);
    let mut sim = Sim::sandbox(&spec);
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::Ashwater));
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let use_potion = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { .. })).unwrap();
    sim.step(use_potion);
    // Ashwater: exhaust any number of cards from the hand.
    assert!(matches!(sim.context(), Context::Choice(_)));
    sim.step(Action::Select { idx: 0 });
    sim.step(Action::Select { idx: 2 });
    assert!(sim.legal_actions().contains(&Action::Deselect { idx: 0 }));
    assert!(!sim.legal_actions().contains(&Action::Select { idx: 0 }));
    sim.step(Action::Deselect { idx: 0 });
    assert!(sim.legal_actions().contains(&Action::Select { idx: 0 }));
    assert_eq!(sim.pending_choice().unwrap().1, &[2]);
    sim.step(Action::Confirm);
    use sts2::core::types::PileType;
    assert_eq!(sim.g.combat().pcs[0].pile(PileType::Exhaust).len(), 1);
    assert_eq!(sim.g.combat().pcs[0].pile(PileType::Hand).len(), 4);
}

/// Combat-layout events create their enemies (rolling HP on the Niche stream) when the room is
/// entered, whether or not the fight happens.
#[test]
fn combat_layout_events_roll_enemy_hp_on_entry() {
    use sts2::core::gen::EventId;
    use sts2::core::state::Stream;
    for (event, enemies) in [(EventId::PunchOff, 2), (EventId::TheLanternKey, 1)] {
        let mut sim = at_map("NICHE");
        let before = sim.g.rngs[Stream::Niche as usize].counter();
        sim.debug_enter_event(event);
        assert_eq!(sim.context(), Context::Choice(SelectKind::Event), "{event:?}");
        assert_eq!(sim.g.rngs[Stream::Niche as usize].counter(), before + enemies, "{event:?}");
        assert_eq!(sim.g.run().prerolled_monster_hp.len() as i32, enemies);
    }
}
