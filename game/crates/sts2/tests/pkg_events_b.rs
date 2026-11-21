//! Package `events-b`: the regular events named M-Z.

mod common;
use common::*;
use sts2::core::dotnet::{Dec, Rng};
use sts2::core::exec::ChoiceItem;
use sts2::core::registry::event_b;
use sts2::core::run::{self, event, relic_bag};
use sts2::*;

// ------------------------------------------------------------------ helpers

/// A run advanced to the map, with relics and potions removed so that only the event under test acts.
fn at_map(seed: &str, character: CharacterId) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, character, 0);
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

fn ironclad(seed: &str) -> Sim {
    at_map(seed, CharacterId::Ironclad)
}

/// Replaces the deck with `cards` (id, upgrade level), in order.
fn set_deck(sim: &mut Sim, cards: &[(CardId, u8)]) -> Vec<CardUid> {
    let old = sim.g.players[0].deck.clone();
    sim.with_cx(|cx| core::cmd::card_pile::remove_from_deck(cx, &old));
    let mut out = Vec::new();
    for &(id, up) in cards {
        let uid = run::add_starting_card(&mut sim.g, PlayerId::P0, id);
        for _ in 0..up {
            core::cmd::card::upgrade(&mut sim.g, uid);
        }
        out.push(uid);
    }
    out
}

fn deck_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).id).collect()
}

fn deck_upgrades(sim: &Sim) -> Vec<u8> {
    sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).upgrade).collect()
}

fn count(sim: &Sim, id: CardId) -> usize {
    deck_ids(sim).iter().filter(|c| **c == id).count()
}

fn set_hp(sim: &mut Sim, hp: i32, max_hp: i32) {
    sim.g.creatures[0].hp = hp;
    sim.g.creatures[0].max_hp = max_hp;
}

fn hp_of(sim: &Sim) -> (i32, i32) {
    (sim.g.creatures[0].hp, sim.g.creatures[0].max_hp)
}

fn relic_ids(sim: &Sim) -> Vec<RelicId> {
    sim.g.players[0].relics.iter().map(|r| r.id).collect()
}

fn has_relic(sim: &Sim, id: RelicId) -> bool {
    relic_ids(sim).contains(&id)
}

fn potion_ids(sim: &Sim) -> Vec<PotionId> {
    sim.g.players[0].potions.iter().flatten().map(|p| p.id).collect()
}

fn give_relics(sim: &mut Sim, relics: &[RelicId]) {
    for r in relics {
        add_relic_silently(&mut sim.g, PlayerId::P0, *r);
    }
}

fn give_potions(sim: &mut Sim, potions: &[PotionId]) {
    for p in potions {
        assert!(add_potion_silently(&mut sim.g, PlayerId::P0, *p));
    }
}

fn sel(sim: &mut Sim, idx: u16) {
    sim.step(Action::Select { idx });
}

/// The current event page's description key.
fn page(sim: &Sim) -> String {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    assert_eq!(req.kind, SelectKind::Event);
    req.page.clone().expect("page key")
}

/// The current event page's options: (key, locked, relic).
fn options(sim: &Sim) -> Vec<(String, bool, Option<RelicId>)> {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    assert_eq!(req.kind, SelectKind::Event);
    req.items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { key, locked, relic, .. } => (key.clone(), *locked, *relic),
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

fn option_keys(sim: &Sim) -> Vec<String> {
    options(sim).into_iter().map(|o| o.0).collect()
}

fn locked(sim: &Sim) -> Vec<bool> {
    options(sim).into_iter().map(|o| o.1).collect()
}

fn kind(sim: &Sim) -> SelectKind {
    match sim.context() {
        Context::Choice(k) => k,
        other => panic!("expected a choice, got {other:?}"),
    }
}

fn choice_cards(sim: &Sim) -> Vec<CardId> {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    req.cards.iter().map(|c| sim.g.card(*c).id).collect()
}

fn reward_items(sim: &Sim) -> Vec<ChoiceItem> {
    assert_eq!(kind(sim), SelectKind::Rewards);
    sim.pending_choice().unwrap().0.items.clone()
}

fn allowed(sim: &Sim, id: EventId) -> bool {
    event_b(id).is_allowed(&sim.g)
}

/// The event's own Rng as it is when the event starts.
fn event_rng(sim: &Sim, id: EventId) -> Rng {
    Rng::new(run::event_seed(&sim.g, PlayerId::P0, id))
}

/// The relic the next `PullNextRelicFromFront` will return.
fn next_relics(sim: &Sim, n: usize) -> Vec<RelicId> {
    let mut g = sim.g.clone();
    (0..n).map(|_| relic_bag::pull_next_relic_from_front(&mut g, PlayerId::P0)).collect()
}

fn transform_pool(sim: &Sim, c: CardUid) -> Vec<CardId> {
    core::factory::default_transformation_options(&sim.g, c, false)
}

fn enchantment_of(sim: &Sim, c: CardUid) -> Option<(EnchantmentId, i32)> {
    sim.g.card(c).enchant.as_ref().map(|e| (e.id, e.amount))
}

/// `TotalFloor` is the number of map-point history entries.
fn set_total_floor(sim: &mut Sim, floor: usize) {
    let entry = sim.g.run().history[0][0].clone();
    let h = &mut sim.g.run_mut().history[0];
    h.clear();
    for _ in 0..floor {
        h.push(entry.clone());
    }
    assert_eq!(run::total_floor_of(&sim.g), floor as i32);
}

/// Five relics that are all tradable (shared pool, no pickup effect, never used up).
const TRADABLE: [RelicId; 5] = [RelicId::Anchor, RelicId::Akabeko, RelicId::BagOfMarbles, RelicId::BronzeScales, RelicId::ArtOfWar];

// ------------------------------------------------------------------ MorphicGrove

#[test]
fn morphic_grove_is_allowed_with_100_gold_and_two_transformable_cards() {
    let mut sim = ironclad("GROVE0");
    sim.g.players[0].gold = 99;
    assert!(!allowed(&sim, EventId::MorphicGrove));
    sim.g.players[0].gold = 100;
    assert!(allowed(&sim, EventId::MorphicGrove));
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0)]);
    assert!(!allowed(&sim, EventId::MorphicGrove));
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0)]);
    assert!(allowed(&sim, EventId::MorphicGrove));
}

#[test]
fn morphic_grove_loner_gains_5_max_hp() {
    let mut sim = ironclad("GROVE1");
    set_hp(&mut sim, 50, 80);
    sim.g.players[0].gold = 120;
    sim.debug_enter_event(EventId::MorphicGrove);
    assert_eq!(page(&sim), "MORPHIC_GROVE.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["MORPHIC_GROVE.pages.INITIAL.options.GROUP", "MORPHIC_GROVE.pages.INITIAL.options.LONER"]);
    assert_eq!(event::var_int(&sim.g, "MaxHp"), 5);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (55, 85));
    assert_eq!(sim.g.players[0].gold, 120);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn morphic_grove_group_takes_all_gold_and_transforms_two_cards() {
    let mut sim = ironclad("GROVE2");
    sim.g.players[0].gold = 137;
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::DefendIronclad, 0), (CardId::Anger, 0)]);
    let mut rng = event_rng(&sim, EventId::MorphicGrove);
    let e1 = rng.next_item(&transform_pool(&sim, deck[1])).unwrap();
    let e2 = rng.next_item(&transform_pool(&sim, deck[3])).unwrap();
    sim.debug_enter_event(EventId::MorphicGrove);
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    pick_card(&mut sim, CardId::Anger);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 0);
    let mut got = deck_ids(&sim);
    let mut want = vec![CardId::StrikeIronclad, CardId::DefendIronclad, e1, e2];
    got.sort_by_key(|c| c.sort_rank());
    want.sort_by_key(|c| c.sort_rank());
    assert_eq!(got, want);
}

// ------------------------------------------------------------------ PotionCourier

#[test]
fn potion_courier_is_allowed_after_act_1() {
    let mut sim = ironclad("COURIER0");
    assert!(!allowed(&sim, EventId::PotionCourier));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::PotionCourier));
}

#[test]
fn potion_courier_grab_offers_three_foul_potions() {
    let mut sim = ironclad("COURIER1");
    sim.debug_enter_event(EventId::PotionCourier);
    assert_eq!(option_keys(&sim), ["POTION_COURIER.pages.INITIAL.options.GRAB_POTIONS", "POTION_COURIER.pages.INITIAL.options.RANSACK"]);
    assert_eq!(event::var_int(&sim.g, "FoulPotions"), 3);
    sel(&mut sim, 0);
    assert_eq!(reward_items(&sim), vec![ChoiceItem::Potion(PotionId::FoulPotion); 3]);
    sel(&mut sim, 0);
    sel(&mut sim, 0);
    assert_eq!(reward_items(&sim), vec![ChoiceItem::Potion(PotionId::FoulPotion); 1]);
    sim.step(Action::Skip);
    assert_eq!(potion_ids(&sim), [PotionId::FoulPotion; 2]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn potion_courier_ransack_offers_a_random_uncommon_potion() {
    let mut sim = ironclad("COURIER2");
    let items: Vec<PotionId> = relic_bag::potion_options(&sim.g, PlayerId::P0, &[]).into_iter().filter(|p| p.def().rarity == PotionRarity::Uncommon).collect();
    assert!(items.len() > 3);
    let expected = sim.g.players[0].rngs[PStream::Rewards as usize].clone().next_item(&items).unwrap();
    sim.debug_enter_event(EventId::PotionCourier);
    sel(&mut sim, 1);
    assert_eq!(reward_items(&sim), [ChoiceItem::Potion(expected)]);
    sel(&mut sim, 0);
    assert_eq!(potion_ids(&sim), [expected]);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ PunchOff

#[test]
fn punch_off_is_allowed_from_floor_6() {
    let mut sim = ironclad("PUNCH0");
    set_total_floor(&mut sim, 5);
    assert!(!allowed(&sim, EventId::PunchOff));
    set_total_floor(&mut sim, 6);
    assert!(allowed(&sim, EventId::PunchOff));
}

#[test]
fn punch_off_nab_adds_injury_and_offers_a_relic() {
    let mut sim = ironclad("PUNCH1");
    let n = sim.g.players[0].deck.len();
    let gold = event_rng(&sim, EventId::PunchOff).next_int_range(91, 99);
    sim.debug_enter_event(EventId::PunchOff);
    assert_eq!(option_keys(&sim), ["PUNCH_OFF.pages.INITIAL.options.NAB", "PUNCH_OFF.pages.INITIAL.options.I_CAN_TAKE_THEM"]);
    assert_eq!(event::var_int(&sim.g, "Gold"), gold);
    assert!((91..=98).contains(&gold));
    sel(&mut sim, 0);
    assert_eq!(count(&sim, CardId::Injury), 1);
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    let items = reward_items(&sim);
    assert_eq!(items.len(), 1);
    let ChoiceItem::Relic(relic) = items[0] else { panic!("expected a relic reward") };
    sel(&mut sim, 0);
    assert_eq!(relic_ids(&sim), [relic]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn punch_off_fight_rewards_a_relic_and_a_potion() {
    let mut sim = ironclad("PUNCH2");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0); 5]);
    let gold_before = sim.g.players[0].gold;
    sim.debug_enter_event(EventId::PunchOff);
    sel(&mut sim, 1);
    assert_eq!(page(&sim), "PUNCH_OFF.pages.I_CAN_TAKE_THEM.description");
    assert_eq!(option_keys(&sim), ["PUNCH_OFF.pages.I_CAN_TAKE_THEM.options.FIGHT"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(sim.g.combat().encounter, Some(EncounterId::PunchOffEventEncounter));
    assert_eq!(sim.g.combat().enemies.len(), 2);
    for i in 0..2 {
        let e = enemy(&sim, 0);
        assert_eq!(sim.g.monster(e).id, MonsterId::PunchConstruct);
        sim.g.creatures[e.0 as usize].hp = 1;
        let _ = i;
        play(&mut sim, CardId::StrikeIronclad, Some(e));
    }
    let items = reward_items(&sim);
    assert_eq!(items.iter().filter(|i| matches!(i, ChoiceItem::Relic(_))).count(), 1);
    assert!(items.iter().filter(|i| matches!(i, ChoiceItem::Potion(_))).count() >= 1);
    assert!(items.iter().any(|i| matches!(i, ChoiceItem::Gold(_))));
    assert!(items.iter().any(|i| matches!(i, ChoiceItem::CardPack(_))));
    let relic_idx = items.iter().position(|i| matches!(i, ChoiceItem::Relic(_))).unwrap();
    let ChoiceItem::Relic(relic) = items[relic_idx] else { unreachable!() };
    sel(&mut sim, relic_idx as u16);
    assert_eq!(relic_ids(&sim), [relic]);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, gold_before);
}

// ------------------------------------------------------------------ RanwidTheElder

fn ranwid(seed: &str) -> Sim {
    let mut sim = ironclad(seed);
    sim.g.act_index = 1;
    sim.g.players[0].gold = 150;
    give_relics(&mut sim, &[RelicId::BurningBlood, RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar]);
    give_potions(&mut sim, &[PotionId::FirePotion, PotionId::BlockPotion]);
    sim
}

#[test]
fn ranwid_is_allowed_with_a_tradable_relic_100_gold_and_a_potion() {
    let mut sim = ranwid("RANWID0");
    assert!(allowed(&sim, EventId::RanwidTheElder));
    sim.g.act_index = 0;
    assert!(!allowed(&sim, EventId::RanwidTheElder));
    sim.g.act_index = 2;
    sim.g.players[0].gold = 99;
    assert!(!allowed(&sim, EventId::RanwidTheElder));
    sim.g.players[0].gold = 100;
    assert!(allowed(&sim, EventId::RanwidTheElder));
    let potions = sim.g.players[0].potions.clone();
    for p in sim.g.players[0].potions.iter_mut() {
        *p = None;
    }
    assert!(!allowed(&sim, EventId::RanwidTheElder));
    sim.g.players[0].potions = potions;
    // A starter relic is not tradable.
    sim.g.players[0].relics.truncate(1);
    assert!(!allowed(&sim, EventId::RanwidTheElder));
}

#[test]
fn ranwid_potion_trades_a_random_potion_for_a_relic() {
    let mut sim = ranwid("RANWID1");
    let mut rng = event_rng(&sim, EventId::RanwidTheElder);
    let potion = rng.next_item(&[PotionId::FirePotion, PotionId::BlockPotion]).unwrap();
    let relic = rng.next_item(&[RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar]).unwrap();
    let expected = next_relics(&sim, 1);
    sim.debug_enter_event(EventId::RanwidTheElder);
    assert_eq!(
        options(&sim),
        [
            ("RANWID_THE_ELDER.pages.INITIAL.options.POTION".to_string(), false, None),
            ("RANWID_THE_ELDER.pages.INITIAL.options.GOLD".to_string(), false, None),
            ("RANWID_THE_ELDER.pages.INITIAL.options.RELIC".to_string(), false, Some(relic)),
        ]
    );
    assert_eq!(event::var_int(&sim.g, "Gold"), 100);
    // The belt is locked during the event.
    assert!(!sim.g.players[0].can_remove_potions);
    assert!(!sim.legal_actions().iter().any(|a| matches!(a, Action::DiscardPotion { .. })));
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    let kept = if potion == PotionId::FirePotion { PotionId::BlockPotion } else { PotionId::FirePotion };
    assert_eq!(potion_ids(&sim), [kept]);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood, RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar, expected[0]]);
    assert_eq!(sim.g.players[0].gold, 150);
    assert!(sim.g.players[0].can_remove_potions);
}

#[test]
fn ranwid_gold_pays_100_for_a_relic() {
    let mut sim = ranwid("RANWID2");
    let expected = next_relics(&sim, 1);
    sim.debug_enter_event(EventId::RanwidTheElder);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 50);
    assert_eq!(potion_ids(&sim).len(), 2);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood, RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar, expected[0]]);
    assert!(sim.g.players[0].can_remove_potions);
}

#[test]
fn ranwid_relic_trades_a_random_tradable_relic_for_two() {
    let mut sim = ranwid("RANWID3");
    let mut rng = event_rng(&sim, EventId::RanwidTheElder);
    rng.next_item(&[PotionId::FirePotion, PotionId::BlockPotion]).unwrap();
    let tradable = [RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar];
    let relic = rng.next_item(&tradable).unwrap();
    let expected = next_relics(&sim, 2);
    sim.debug_enter_event(EventId::RanwidTheElder);
    assert_eq!(options(&sim)[2].2, Some(relic));
    sel(&mut sim, 2);
    assert_eq!(sim.context(), Context::Map);
    let mut want: Vec<RelicId> = vec![RelicId::BurningBlood];
    want.extend(tradable.iter().copied().filter(|r| *r != relic));
    want.extend(expected);
    assert_eq!(relic_ids(&sim), want);
    assert_eq!(potion_ids(&sim).len(), 2);
    assert_eq!(sim.g.players[0].gold, 150);
    assert!(sim.g.players[0].can_remove_potions);
}

#[test]
fn ranwid_locks_the_potion_and_relic_options_without_them() {
    let mut sim = ironclad("RANWID4");
    give_relics(&mut sim, &[RelicId::BurningBlood]);
    sim.g.players[0].gold = 30;
    let expected = next_relics(&sim, 1);
    sim.debug_enter_event(EventId::RanwidTheElder);
    assert_eq!(
        option_keys(&sim),
        [
            "RANWID_THE_ELDER.pages.INITIAL.options.POTION_LOCKED",
            "RANWID_THE_ELDER.pages.INITIAL.options.GOLD",
            "RANWID_THE_ELDER.pages.INITIAL.options.RELIC_LOCKED"
        ]
    );
    assert_eq!(locked(&sim), [true, false, true]);
    assert_eq!(sim.legal_actions().iter().filter(|a| matches!(a, Action::Select { .. })).count(), 1);
    // The gold option is never locked: it takes what there is.
    sel(&mut sim, 1);
    assert_eq!(sim.g.players[0].gold, 0);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood, expected[0]]);
}

// ------------------------------------------------------------------ Reflections

#[test]
fn reflections_touch_a_mirror_downgrades_two_and_upgrades_four() {
    let mut sim = ironclad("MIRROR1");
    let deck = set_deck(
        &mut sim,
        &[
            (CardId::StrikeIronclad, 1),
            (CardId::DefendIronclad, 1),
            (CardId::Bash, 1),
            (CardId::Anger, 0),
            (CardId::ShrugItOff, 0),
            (CardId::PommelStrike, 0),
            (CardId::Decay, 0),
        ],
    );
    // Replay the C# with the event's Rng.
    let mut rng = event_rng(&sim, EventId::Reflections);
    let mut up: Vec<u8> = vec![1, 1, 1, 0, 0, 0, 0];
    let mut upgraded: Vec<usize> = vec![0, 1, 2];
    for _ in 0..2 {
        let i = rng.next_item(&upgraded).unwrap();
        upgraded.retain(|x| *x != i);
        up[i] = 0;
    }
    // The curse is not upgradable.
    let mut upgradable: Vec<usize> = (0..6).filter(|i| up[*i] == 0).collect();
    assert_eq!(upgradable.len(), 5);
    for _ in 0..4 {
        let i = rng.next_item(&upgradable).unwrap();
        upgradable.retain(|x| *x != i);
        up[i] = 1;
    }
    sim.debug_enter_event(EventId::Reflections);
    assert_eq!(option_keys(&sim), ["REFLECTIONS.pages.INITIAL.options.TOUCH_A_MIRROR", "REFLECTIONS.pages.INITIAL.options.SHATTER"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].deck, deck);
    assert_eq!(deck_upgrades(&sim), up);
    assert_eq!(up.iter().filter(|u| **u == 1).count(), 5);
}

#[test]
fn reflections_touch_a_mirror_with_little_to_change() {
    let mut sim = ironclad("MIRROR2");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::Decay, 0)]);
    sim.debug_enter_event(EventId::Reflections);
    sel(&mut sim, 0);
    // The one upgraded card is downgraded, then it is the only upgradable card.
    assert_eq!(deck_upgrades(&sim), [1, 0]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn reflections_shatter_duplicates_the_deck_and_adds_bad_luck() {
    let mut sim = ironclad("MIRROR3");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::Bash, 0), (CardId::Anger, 0)]);
    sim.debug_enter_event(EventId::Reflections);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(
        deck_ids(&sim),
        [CardId::StrikeIronclad, CardId::Bash, CardId::Anger, CardId::StrikeIronclad, CardId::Bash, CardId::Anger, CardId::BadLuck]
    );
    assert_eq!(deck_upgrades(&sim), [1, 0, 0, 1, 0, 0, 0]);
}

// ------------------------------------------------------------------ RelicTrader

#[test]
fn relic_trader_is_allowed_after_act_1_with_five_tradable_relics() {
    let mut sim = ironclad("TRADER0");
    give_relics(&mut sim, &TRADABLE);
    assert!(!allowed(&sim, EventId::RelicTrader));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::RelicTrader));
    // Starter, event and pickup-effect relics do not count.
    sim.g.players[0].relics.pop();
    give_relics(&mut sim, &[RelicId::BurningBlood, RelicId::ChosenCheese, RelicId::Byrdpip]);
    assert!(!allowed(&sim, EventId::RelicTrader));
    let pickup = RelicId::ALL.iter().copied().find(|r| r.def().upon_pickup && r.def().rarity == RelicRarity::Common).expect("a common pickup relic");
    give_relics(&mut sim, &[pickup]);
    assert!(!allowed(&sim, EventId::RelicTrader));
    give_relics(&mut sim, &[RelicId::BloodVial]);
    assert!(allowed(&sim, EventId::RelicTrader));
}

/// `OwnedRelics`: the tradable relics sorted by id, shuffled with the event Rng, first three.
fn trader_owned(sim: &Sim) -> Vec<RelicId> {
    let mut list = TRADABLE.to_vec();
    list.sort_by_key(|r| r.sort_rank());
    event_rng(sim, EventId::RelicTrader).shuffle(&mut list);
    list.truncate(3);
    list
}

#[test]
fn relic_trader_trades_the_chosen_relic_for_its_counterpart() {
    for pick in 0..3usize {
        let mut sim = ironclad("TRADER1");
        sim.g.act_index = 1;
        give_relics(&mut sim, &[RelicId::BurningBlood]);
        give_relics(&mut sim, &TRADABLE);
        let owned = trader_owned(&sim);
        let new = next_relics(&sim, 3);
        sim.debug_enter_event(EventId::RelicTrader);
        assert_eq!(
            option_keys(&sim),
            ["RELIC_TRADER.pages.INITIAL.options.TOP", "RELIC_TRADER.pages.INITIAL.options.MIDDLE", "RELIC_TRADER.pages.INITIAL.options.BOTTOM"]
        );
        sel(&mut sim, pick as u16);
        assert_eq!(sim.context(), Context::Map);
        let mut want: Vec<RelicId> = vec![RelicId::BurningBlood];
        want.extend(TRADABLE.iter().copied().filter(|r| *r != owned[pick]));
        want.push(new[pick]);
        assert_eq!(relic_ids(&sim), want);
        // All three new relics left the grab bag.
        for r in &new {
            assert!(!sim.g.players[0].relic_bag.contains(*r) || r.def().stackable);
        }
    }
}

#[test]
fn relic_trader_with_two_tradable_relics_offers_two_trades() {
    let mut sim = ironclad("TRADER2");
    give_relics(&mut sim, &[RelicId::BurningBlood, RelicId::Anchor, RelicId::Akabeko]);
    sim.debug_enter_event(EventId::RelicTrader);
    assert_eq!(option_keys(&sim), ["RELIC_TRADER.pages.INITIAL.options.TOP", "RELIC_TRADER.pages.INITIAL.options.MIDDLE"]);
}

#[test]
fn relic_trader_without_tradable_relics_only_proceeds() {
    let mut sim = ironclad("TRADER3");
    give_relics(&mut sim, &[RelicId::BurningBlood]);
    let bag = sim.g.players[0].relic_bag.clone();
    sim.debug_enter_event(EventId::RelicTrader);
    assert_eq!(option_keys(&sim), ["PROCEED"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood]);
    // `NewRelics` was never generated.
    assert_eq!(sim.g.players[0].relic_bag, bag);
}

// ------------------------------------------------------------------ RoomFullOfCheese

#[test]
fn room_full_of_cheese_is_allowed_in_the_first_two_acts() {
    let mut sim = ironclad("CHEESE0");
    assert!(allowed(&sim, EventId::RoomFullOfCheese));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::RoomFullOfCheese));
    sim.g.act_index = 2;
    assert!(!allowed(&sim, EventId::RoomFullOfCheese));
}

#[test]
fn room_full_of_cheese_gorge_picks_two_of_eight_commons() {
    let mut sim = ironclad("CHEESE1");
    let deck_before = deck_ids(&sim);
    sim.debug_enter_event(EventId::RoomFullOfCheese);
    assert_eq!(option_keys(&sim), ["ROOM_FULL_OF_CHEESE.pages.INITIAL.options.GORGE", "ROOM_FULL_OF_CHEESE.pages.INITIAL.options.SEARCH"]);
    assert_eq!(event::var_int(&sim.g, "Damage"), 14);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::SimpleGridForRewards);
    let offered = choice_cards(&sim);
    assert_eq!(offered.len(), 8);
    for (i, c) in offered.iter().enumerate() {
        assert_eq!(c.def().pool, Some(CardPoolId::IroncladCardPool));
        assert_eq!(c.def().rarity, CardRarity::Common);
        assert!(!offered[..i].contains(c), "duplicate {c:?}");
    }
    assert!(!sim.legal_actions().contains(&Action::Skip));
    sel(&mut sim, 6);
    assert_eq!(kind(&sim), SelectKind::SimpleGridForRewards);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    let mut expected = deck_before;
    expected.push(offered[6]);
    expected.push(offered[1]);
    let mut got = deck_ids(&sim);
    got.sort_by_key(|c| c.sort_rank());
    expected.sort_by_key(|c| c.sort_rank());
    assert_eq!(got, expected);
}

#[test]
fn room_full_of_cheese_search_costs_14_hp_for_chosen_cheese() {
    let mut sim = ironclad("CHEESE2");
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::RoomFullOfCheese);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (36, 80));
    assert_eq!(relic_ids(&sim), [RelicId::ChosenCheese]);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ RoundTeaParty

#[test]
fn round_tea_party_is_allowed_with_12_hp() {
    let mut sim = ironclad("TEA0");
    set_hp(&mut sim, 11, 80);
    assert!(!allowed(&sim, EventId::RoundTeaParty));
    set_hp(&mut sim, 12, 80);
    assert!(allowed(&sim, EventId::RoundTeaParty));
}

#[test]
fn round_tea_party_enjoy_tea_heals_fully_and_grants_royal_poison() {
    let mut sim = ironclad("TEA1");
    set_hp(&mut sim, 30, 80);
    sim.debug_enter_event(EventId::RoundTeaParty);
    assert_eq!(option_keys(&sim), ["ROUND_TEA_PARTY.pages.INITIAL.options.ENJOY_TEA", "ROUND_TEA_PARTY.pages.INITIAL.options.PICK_FIGHT"]);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (80, 80));
    assert_eq!(relic_ids(&sim), [RelicId::RoyalPoison]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn round_tea_party_pick_fight_costs_11_hp_for_a_relic() {
    let mut sim = ironclad("TEA2");
    set_hp(&mut sim, 30, 80);
    let expected = next_relics(&sim, 1);
    sim.debug_enter_event(EventId::RoundTeaParty);
    assert_eq!(event::var_int(&sim.g, "Damage"), 11);
    sel(&mut sim, 1);
    assert_eq!(page(&sim), "ROUND_TEA_PARTY.pages.PICK_FIGHT.description");
    assert_eq!(option_keys(&sim), ["ROUND_TEA_PARTY.pages.PICK_FIGHT.options.CONTINUE_FIGHT"]);
    assert_eq!(hp_of(&sim), (30, 80));
    sel(&mut sim, 0);
    // 30 - 11; the pulled relic may add to it on pickup, never take away.
    assert!(hp_of(&sim).0 >= 19);
    assert_eq!(relic_ids(&sim), expected);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ SapphireSeed

#[test]
fn sapphire_seed_eat_heals_9_and_upgrades_a_card() {
    let mut sim = ironclad("SEED1");
    set_hp(&mut sim, 50, 80);
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::SapphireSeed);
    assert_eq!(option_keys(&sim), ["SAPPHIRE_SEED.pages.INITIAL.options.EAT", "SAPPHIRE_SEED.pages.INITIAL.options.PLANT"]);
    assert_eq!(event::var_int(&sim.g, "Heal"), 9);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (59, 80));
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    assert_eq!(choice_cards(&sim), [CardId::Bash, CardId::DefendIronclad]);
    pick_card(&mut sim, CardId::DefendIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_upgrades(&sim), [1, 0, 1]);
}

#[test]
fn sapphire_seed_plant_enchants_a_card_with_sown() {
    let mut sim = ironclad("SEED2");
    set_hp(&mut sim, 50, 80);
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Decay, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::SapphireSeed);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::Bash]);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[2]), Some((EnchantmentId::Sown, 1)));
    assert_eq!(enchantment_of(&sim, deck[0]), None);
    assert_eq!(hp_of(&sim), (50, 80));
}

// ------------------------------------------------------------------ SelfHelpBook

#[test]
fn self_help_book_enchants_a_card_of_the_matching_type() {
    let cases = [
        (0u16, CardId::Bash, EnchantmentId::Sharp, vec![CardId::StrikeIronclad, CardId::Bash]),
        (1, CardId::ShrugItOff, EnchantmentId::Nimble, vec![CardId::DefendIronclad, CardId::ShrugItOff]),
        (2, CardId::Inflame, EnchantmentId::Swift, vec![CardId::Inflame, CardId::DemonForm]),
    ];
    for (idx, pick, enchantment, offered) in cases {
        let mut sim = ironclad("BOOK1");
        let deck = set_deck(
            &mut sim,
            &[
                (CardId::StrikeIronclad, 0),
                (CardId::DefendIronclad, 0),
                (CardId::Inflame, 0),
                (CardId::Bash, 0),
                (CardId::ShrugItOff, 0),
                (CardId::DemonForm, 0),
                (CardId::Decay, 0),
            ],
        );
        sim.debug_enter_event(EventId::SelfHelpBook);
        assert_eq!(
            option_keys(&sim),
            [
                "SELF_HELP_BOOK.pages.INITIAL.options.READ_THE_BACK",
                "SELF_HELP_BOOK.pages.INITIAL.options.READ_PASSAGE",
                "SELF_HELP_BOOK.pages.INITIAL.options.READ_ENTIRE_BOOK"
            ]
        );
        assert_eq!(locked(&sim), [false, false, false]);
        for k in ["Enchantment1Amount", "Enchantment2Amount", "Enchantment3Amount"] {
            assert_eq!(event::var_int(&sim.g, k), 2);
        }
        sel(&mut sim, idx);
        assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
        assert_eq!(choice_cards(&sim), offered);
        pick_card(&mut sim, pick);
        assert_eq!(sim.context(), Context::Map);
        for c in &deck {
            let want = if sim.g.card(*c).id == pick { Some((enchantment, 2)) } else { None };
            assert_eq!(enchantment_of(&sim, *c), want);
        }
    }
}

#[test]
fn self_help_book_locks_options_without_a_matching_card() {
    let mut sim = ironclad("BOOK2");
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Decay, 0)]);
    sim.debug_enter_event(EventId::SelfHelpBook);
    assert_eq!(
        option_keys(&sim),
        [
            "SELF_HELP_BOOK.pages.INITIAL.options.READ_THE_BACK",
            "SELF_HELP_BOOK.pages.INITIAL.options.READ_PASSAGE_LOCKED",
            "SELF_HELP_BOOK.pages.INITIAL.options.READ_ENTIRE_BOOK_LOCKED"
        ]
    );
    assert_eq!(locked(&sim), [false, true, true]);
    // A single candidate needs no selection.
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[0]), Some((EnchantmentId::Sharp, 2)));
}

#[test]
fn self_help_book_without_any_candidate_can_only_be_skipped() {
    let mut sim = ironclad("BOOK3");
    let deck = set_deck(&mut sim, &[(CardId::Decay, 0), (CardId::Injury, 0)]);
    sim.debug_enter_event(EventId::SelfHelpBook);
    assert_eq!(option_keys(&sim), ["SELF_HELP_BOOK.pages.INITIAL.options.NO_OPTIONS"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert!(deck.iter().all(|c| enchantment_of(&sim, *c).is_none()));
}

// ------------------------------------------------------------------ SlipperyBridge

const BRIDGE_DECK: [(CardId, u8); 6] = [
    (CardId::StrikeIronclad, 0),
    (CardId::DefendIronclad, 0),
    (CardId::Bash, 0),
    (CardId::Anger, 0),
    (CardId::ShrugItOff, 0),
    (CardId::PommelStrike, 0),
];

/// `GetNewRandomCard` replayed over deck indices.
fn bridge_next(sim: &Sim, deck: &[CardUid], rng: &mut Rng, current: &mut Option<CardUid>, skipped: &mut Vec<CardUid>) {
    let id = |c: CardUid| sim.g.card(c).id;
    let mut list: Vec<CardUid> = match *current {
        None => deck.iter().copied().filter(|c| id(*c).def().rarity != CardRarity::Basic).collect(),
        Some(prev) => {
            if !skipped.contains(&prev) {
                skipped.push(prev);
            }
            deck.iter().copied().filter(|c| id(*c) != id(prev)).collect()
        }
    };
    list.retain(|c| !skipped.contains(c));
    if list.is_empty() {
        list = deck.to_vec();
    }
    *current = rng.next_item(&list);
}

#[test]
fn slippery_bridge_is_allowed_after_floor_6_with_a_removable_card() {
    let mut sim = ironclad("BRIDGE0");
    set_total_floor(&mut sim, 6);
    assert!(!allowed(&sim, EventId::SlipperyBridge));
    set_total_floor(&mut sim, 7);
    assert!(allowed(&sim, EventId::SlipperyBridge));
    set_deck(&mut sim, &[]);
    assert!(!allowed(&sim, EventId::SlipperyBridge));
}

#[test]
fn slippery_bridge_overcome_removes_a_random_non_basic_card() {
    let mut sim = ironclad("BRIDGE1");
    set_hp(&mut sim, 80, 80);
    let deck = set_deck(&mut sim, &BRIDGE_DECK);
    let mut rng = event_rng(&sim, EventId::SlipperyBridge);
    let lost = rng.next_item(&deck[3..]).unwrap();
    sim.debug_enter_event(EventId::SlipperyBridge);
    assert_eq!(page(&sim), "SLIPPERY_BRIDGE.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["SLIPPERY_BRIDGE.pages.INITIAL.options.OVERCOME", "SLIPPERY_BRIDGE.pages.INITIAL.options.HOLD_ON_0"]);
    assert_eq!(event::var_int(&sim.g, "HpLoss"), 3);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].deck, deck.iter().copied().filter(|c| *c != lost).collect::<Vec<_>>());
    assert_eq!(hp_of(&sim), (80, 80));
}

#[test]
fn slippery_bridge_hold_on_costs_more_each_time_and_rerolls_the_card() {
    let mut sim = ironclad("BRIDGE2");
    set_hp(&mut sim, 80, 80);
    let deck = set_deck(&mut sim, &BRIDGE_DECK);
    let mut rng = event_rng(&sim, EventId::SlipperyBridge);
    let (mut current, mut skipped) = (None, Vec::new());
    bridge_next(&sim, &deck, &mut rng, &mut current, &mut skipped);
    sim.debug_enter_event(EventId::SlipperyBridge);
    let mut hp = 80;
    let suffix = |n: i32| if n >= 7 { "LOOP".to_string() } else { n.to_string() };
    for n in 1..=9 {
        sel(&mut sim, 1);
        hp -= 2 + n;
        assert_eq!(hp_of(&sim), (hp, 80));
        bridge_next(&sim, &deck, &mut rng, &mut current, &mut skipped);
        assert_eq!(page(&sim), format!("SLIPPERY_BRIDGE.pages.HOLD_ON_{}.description", suffix(n - 1)));
        assert_eq!(
            option_keys(&sim),
            ["SLIPPERY_BRIDGE.pages.INITIAL.options.OVERCOME".to_string(), format!("SLIPPERY_BRIDGE.pages.HOLD_ON_{}.options.HOLD_ON_{}", suffix(n - 1), suffix(n))]
        );
        assert_eq!(event::var_int(&sim.g, "HpLoss"), 3 + n);
    }
    // 3 + 4 + ... + 11
    assert_eq!(hp, 80 - 63);
    // Every card has been skipped once by now, basics included.
    assert!(skipped.len() >= 6);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].deck, deck.iter().copied().filter(|c| Some(*c) != current).collect::<Vec<_>>());
}

#[test]
fn slippery_bridge_lethal_hold_on_ends_the_run() {
    let mut sim = ironclad("BRIDGE3");
    set_hp(&mut sim, 5, 80);
    set_deck(&mut sim, &BRIDGE_DECK);
    sim.debug_enter_event(EventId::SlipperyBridge);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (2, 80));
    sel(&mut sim, 1);
    assert!(sim.g.lost);
    assert!(sim.pending_choice().is_none());
    assert_eq!(sim.g.players[0].deck.len(), 6);
}

// ------------------------------------------------------------------ SpiralingWhirlpool

#[test]
fn spiraling_whirlpool_is_allowed_with_a_basic_strike_or_defend() {
    let mut sim = ironclad("WHIRL0");
    assert!(allowed(&sim, EventId::SpiralingWhirlpool));
    set_deck(&mut sim, &[(CardId::Bash, 0), (CardId::Anger, 0), (CardId::PerfectedStrike, 0)]);
    assert!(!allowed(&sim, EventId::SpiralingWhirlpool));
    set_deck(&mut sim, &[(CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    assert!(allowed(&sim, EventId::SpiralingWhirlpool));
}

#[test]
fn spiraling_whirlpool_observe_enchants_a_basic_strike_or_defend() {
    let mut sim = ironclad("WHIRL1");
    let deck = set_deck(&mut sim, &[(CardId::Bash, 0), (CardId::StrikeIronclad, 0), (CardId::Anger, 0), (CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::SpiralingWhirlpool);
    assert_eq!(option_keys(&sim), ["SPIRALING_WHIRLPOOL.pages.INITIAL.options.OBSERVE", "SPIRALING_WHIRLPOOL.pages.INITIAL.options.DRINK"]);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::DefendIronclad]);
    pick_card(&mut sim, CardId::DefendIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[3]), Some((EnchantmentId::Spiral, 1)));
    assert_eq!(enchantment_of(&sim, deck[1]), None);
}

#[test]
fn spiraling_whirlpool_drink_heals_a_third_of_max_hp() {
    for (max, heal) in [(80, 26), (100, 33), (50, 16)] {
        let mut sim = ironclad("WHIRL2");
        set_hp(&mut sim, 10, max);
        sim.debug_enter_event(EventId::SpiralingWhirlpool);
        // 0.33 * MaxHp, truncated when healing.
        assert_eq!(event::var(&sim.g, "Heal"), Dec::from_i32(max) * sts2::core::dec!(0.33));
        sel(&mut sim, 1);
        assert_eq!(hp_of(&sim), (10 + heal, max));
        assert_eq!(sim.context(), Context::Map);
    }
}

// ------------------------------------------------------------------ SpiritGrafter

#[test]
fn spirit_grafter_let_it_in_heals_25_and_adds_metamorphosis() {
    let mut sim = ironclad("GRAFT1");
    set_hp(&mut sim, 30, 80);
    let n = sim.g.players[0].deck.len();
    sim.debug_enter_event(EventId::SpiritGrafter);
    assert_eq!(option_keys(&sim), ["SPIRIT_GRAFTER.pages.INITIAL.options.LET_IT_IN", "SPIRIT_GRAFTER.pages.INITIAL.options.REJECTION"]);
    assert_eq!((event::var_int(&sim.g, "RejectionHpLoss"), event::var_int(&sim.g, "LetItInHealAmount")), (10, 25));
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (55, 80));
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(*deck_ids(&sim).last().unwrap(), CardId::Metamorphosis);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn spirit_grafter_rejection_upgrades_a_card_for_10_hp() {
    let mut sim = ironclad("GRAFT2");
    set_hp(&mut sim, 30, 80);
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::SpiritGrafter);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    // The HP is lost after the upgrade.
    assert_eq!(hp_of(&sim), (30, 80));
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(hp_of(&sim), (20, 80));
    assert_eq!(deck_upgrades(&sim), [0, 1]);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ StoneOfAllTime

#[test]
fn stone_of_all_time_is_allowed_in_act_2_with_a_potion() {
    let mut sim = ironclad("STONE0");
    give_potions(&mut sim, &[PotionId::FirePotion]);
    assert!(!allowed(&sim, EventId::StoneOfAllTime));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::StoneOfAllTime));
    sim.g.act_index = 2;
    assert!(!allowed(&sim, EventId::StoneOfAllTime));
    sim.g.act_index = 1;
    sim.g.players[0].potions[0] = None;
    assert!(!allowed(&sim, EventId::StoneOfAllTime));
}

#[test]
fn stone_of_all_time_lift_drinks_a_random_potion_for_10_max_hp() {
    let mut sim = ironclad("STONE1");
    set_hp(&mut sim, 50, 80);
    give_potions(&mut sim, &[PotionId::FirePotion, PotionId::BlockPotion, PotionId::FoulPotion]);
    let all = [PotionId::FirePotion, PotionId::BlockPotion, PotionId::FoulPotion];
    let mut rng = event_rng(&sim, EventId::StoneOfAllTime);
    let potion = rng.next_item(&all).unwrap();
    rng.next_int(100);
    sim.debug_enter_event(EventId::StoneOfAllTime);
    assert_eq!(option_keys(&sim), ["STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT", "STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH"]);
    assert_eq!(
        (event::var_int(&sim.g, "DrinkMaxHpGain"), event::var_int(&sim.g, "PushHpLoss"), event::var_int(&sim.g, "PushVigorousAmount")),
        (10, 6, 8)
    );
    assert!(!sim.g.players[0].can_remove_potions);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(hp_of(&sim), (60, 90));
    assert_eq!(potion_ids(&sim), all.iter().copied().filter(|p| *p != potion).collect::<Vec<_>>());
    assert!(sim.g.players[0].can_remove_potions);
}

#[test]
fn stone_of_all_time_push_costs_6_hp_for_vigorous_8() {
    let mut sim = ironclad("STONE2");
    set_hp(&mut sim, 50, 80);
    give_potions(&mut sim, &[PotionId::FirePotion]);
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::StoneOfAllTime);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (44, 80));
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    // Vigorous only goes on attacks.
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::Bash]);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[2]), Some((EnchantmentId::Vigorous, 8)));
    assert_eq!(potion_ids(&sim), [PotionId::FirePotion]);
    assert!(sim.g.players[0].can_remove_potions);
}

#[test]
fn stone_of_all_time_locks_what_cannot_be_done() {
    let mut sim = ironclad("STONE3");
    sim.debug_enter_event(EventId::StoneOfAllTime);
    assert_eq!(option_keys(&sim), ["STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT_LOCKED", "STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH"]);
    assert_eq!(locked(&sim), [true, false]);

    let mut sim = ironclad("STONE3");
    give_potions(&mut sim, &[PotionId::FirePotion]);
    set_deck(&mut sim, &[(CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::StoneOfAllTime);
    assert_eq!(option_keys(&sim), ["STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT", "STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH_LOCKED"]);
    assert_eq!(locked(&sim), [false, true]);
}

// ------------------------------------------------------------------ SunkenStatue

#[test]
fn sunken_statue_grab_sword_grants_sword_of_stone() {
    let mut sim = ironclad("STATUE1");
    set_hp(&mut sim, 50, 80);
    let gold = sim.g.players[0].gold;
    sim.debug_enter_event(EventId::SunkenStatue);
    assert_eq!(option_keys(&sim), ["SUNKEN_STATUE.pages.INITIAL.options.GRAB_SWORD", "SUNKEN_STATUE.pages.INITIAL.options.DIVE_INTO_WATER"]);
    sel(&mut sim, 0);
    assert_eq!(relic_ids(&sim), [RelicId::SwordOfStone]);
    assert_eq!((hp_of(&sim), sim.g.players[0].gold), ((50, 80), gold));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn sunken_statue_dive_gives_101_to_121_gold_for_7_hp() {
    let mut seen = Vec::new();
    for seed in ["STATUE2", "STATUE3", "STATUE4", "STATUE5"] {
        let mut sim = ironclad(seed);
        set_hp(&mut sim, 50, 80);
        sim.g.players[0].gold = 10;
        let expected = 111 + event_rng(&sim, EventId::SunkenStatue).next_int_range(-10, 11);
        sim.debug_enter_event(EventId::SunkenStatue);
        assert_eq!((event::var_int(&sim.g, "Gold"), event::var_int(&sim.g, "HpLoss")), (expected, 7));
        assert!((101..=121).contains(&expected));
        sel(&mut sim, 1);
        assert_eq!(sim.g.players[0].gold, 10 + expected);
        assert_eq!(hp_of(&sim), (43, 80));
        assert!(sim.g.players[0].relics.is_empty());
        assert_eq!(sim.context(), Context::Map);
        seen.push(expected);
    }
    assert!(seen.iter().any(|g| *g != seen[0]));
}

// ------------------------------------------------------------------ SunkenTreasury

fn treasury_gold(sim: &Sim) -> (i32, i32) {
    let mut rng = event_rng(sim, EventId::SunkenTreasury);
    let small = 60 + rng.next_int(16) - 8;
    let large = 333 + rng.next_int(61) - 30;
    assert!((52..=67).contains(&small));
    assert!((303..=363).contains(&large));
    (small, large)
}

#[test]
fn sunken_treasury_first_chest_gives_52_to_67_gold() {
    let mut sim = ironclad("TREASURY1");
    sim.g.players[0].gold = 5;
    let n = sim.g.players[0].deck.len();
    let (small, large) = treasury_gold(&sim);
    sim.debug_enter_event(EventId::SunkenTreasury);
    assert_eq!(option_keys(&sim), ["SUNKEN_TREASURY.pages.INITIAL.options.FIRST_CHEST", "SUNKEN_TREASURY.pages.INITIAL.options.SECOND_CHEST"]);
    assert_eq!((event::var_int(&sim.g, "SmallChestGold"), event::var_int(&sim.g, "LargeChestGold")), (small, large));
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 5 + small);
    assert_eq!(sim.g.players[0].deck.len(), n);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn sunken_treasury_second_chest_gives_303_to_363_gold_and_greed() {
    let mut sim = ironclad("TREASURY2");
    sim.g.players[0].gold = 5;
    let n = sim.g.players[0].deck.len();
    let (_, large) = treasury_gold(&sim);
    sim.debug_enter_event(EventId::SunkenTreasury);
    sel(&mut sim, 1);
    assert_eq!(sim.g.players[0].gold, 5 + large);
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(count(&sim, CardId::Greed), 1);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ Symbiote

#[test]
fn symbiote_is_allowed_after_act_1() {
    let mut sim = ironclad("SYMB0");
    assert!(!allowed(&sim, EventId::Symbiote));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::Symbiote));
}

#[test]
fn symbiote_approach_corrupts_an_attack() {
    let mut sim = ironclad("SYMB1");
    let deck = set_deck(&mut sim, &[(CardId::DefendIronclad, 0), (CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)]);
    sim.debug_enter_event(EventId::Symbiote);
    assert_eq!(option_keys(&sim), ["SYMBIOTE.pages.INITIAL.options.APPROACH", "SYMBIOTE.pages.INITIAL.options.KILL_WITH_FIRE"]);
    assert_eq!(event::var_int(&sim.g, "Cards"), 1);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::Bash]);
    pick_card(&mut sim, CardId::StrikeIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[1]), Some((EnchantmentId::Corrupted, 1)));
}

#[test]
fn symbiote_approach_is_locked_without_an_attack() {
    let mut sim = ironclad("SYMB2");
    set_deck(&mut sim, &[(CardId::DefendIronclad, 0), (CardId::Inflame, 0)]);
    sim.debug_enter_event(EventId::Symbiote);
    assert_eq!(option_keys(&sim), ["SYMBIOTE.pages.INITIAL.options.APPROACH_LOCKED", "SYMBIOTE.pages.INITIAL.options.KILL_WITH_FIRE"]);
    assert_eq!(locked(&sim), [true, false]);
}

#[test]
fn symbiote_kill_with_fire_transforms_one_card() {
    let mut sim = ironclad("SYMB3");
    let deck = set_deck(&mut sim, &[(CardId::DefendIronclad, 0), (CardId::StrikeIronclad, 0), (CardId::Bash, 0)]);
    let expected = event_rng(&sim, EventId::Symbiote).next_item(&transform_pool(&sim, deck[0])).unwrap();
    sim.debug_enter_event(EventId::Symbiote);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    pick_card(&mut sim, CardId::DefendIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::Bash, expected]);
}

// ------------------------------------------------------------------ TabletOfTruth

#[test]
fn tablet_of_truth_smash_heals_20() {
    let mut sim = ironclad("TABLET1");
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::TabletOfTruth);
    assert_eq!(option_keys(&sim), ["TABLET_OF_TRUTH.pages.INITIAL.options.DECIPHER_1", "TABLET_OF_TRUTH.pages.INITIAL.options.SMASH"]);
    assert_eq!((event::var_int(&sim.g, "SmashHPGain"), event::var_int(&sim.g, "DecipherMaxHpLoss")), (20, 3));
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (70, 80));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn tablet_of_truth_decipher_five_times_leaves_1_max_hp_and_upgrades_everything() {
    let mut sim = ironclad("TABLET2");
    set_hp(&mut sim, 80, 80);
    let deck = set_deck(
        &mut sim,
        &[
            (CardId::StrikeIronclad, 0),
            (CardId::DefendIronclad, 0),
            (CardId::Bash, 0),
            (CardId::Anger, 0),
            (CardId::ShrugItOff, 0),
            (CardId::PommelStrike, 0),
            (CardId::Inflame, 0),
            (CardId::Decay, 0),
        ],
    );
    let mut rng = event_rng(&sim, EventId::TabletOfTruth);
    let mut upgradable: Vec<CardUid> = deck[..7].to_vec();
    sim.debug_enter_event(EventId::TabletOfTruth);
    let mut max = 80;
    for (n, (loss, next)) in [(3, 6), (6, 12), (12, 24), (24, 34)].into_iter().enumerate() {
        let n = n + 1;
        sel(&mut sim, 0);
        max -= loss;
        assert_eq!(hp_of(&sim), (max, max));
        let up = rng.next_item(&upgradable).unwrap();
        upgradable.retain(|c| *c != up);
        let upgraded: Vec<CardUid> = deck.iter().copied().filter(|c| sim.g.card(*c).upgrade == 1).collect();
        assert_eq!(upgraded.len(), n);
        assert!(upgraded.contains(&up));
        assert_eq!(page(&sim), format!("TABLET_OF_TRUTH.pages.DECIPHER_{n}.description"));
        assert_eq!(
            option_keys(&sim),
            [format!("TABLET_OF_TRUTH.pages.DECIPHER_{n}.options.DECIPHER"), "TABLET_OF_TRUTH.pages.DECIPHER.options.GIVE_UP".to_string()]
        );
        assert_eq!(event::var_int(&sim.g, "DecipherMaxHpLoss"), next);
    }
    assert_eq!(max, 35);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (1, 1));
    assert_eq!(deck_upgrades(&sim), [1, 1, 1, 1, 1, 1, 1, 0]);
    assert!(!sim.g.lost);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn tablet_of_truth_give_up_keeps_what_was_gained() {
    let mut sim = ironclad("TABLET3");
    set_hp(&mut sim, 40, 80);
    sim.debug_enter_event(EventId::TabletOfTruth);
    sel(&mut sim, 0);
    sel(&mut sim, 0);
    // 80 - 3 - 6 max HP; current HP is untouched while it fits.
    assert_eq!(hp_of(&sim), (40, 71));
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(hp_of(&sim), (40, 71));
    assert_eq!(deck_upgrades(&sim).iter().filter(|u| **u == 1).count(), 2);
}

#[test]
fn tablet_of_truth_kills_when_the_cost_reaches_max_hp() {
    let mut sim = ironclad("TABLET4");
    set_hp(&mut sim, 20, 20);
    sim.debug_enter_event(EventId::TabletOfTruth);
    sel(&mut sim, 0);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (11, 11));
    assert!(!sim.g.lost);
    // 12 is not less than 11 max HP.
    sel(&mut sim, 0);
    assert!(sim.g.lost);
    assert!(sim.pending_choice().is_none());
    assert_eq!(sim.g.creatures[0].max_hp, 1);
    assert_eq!(deck_upgrades(&sim).iter().filter(|u| **u == 1).count(), 2);
}

// ------------------------------------------------------------------ TeaMaster

#[test]
fn tea_master_is_allowed_in_the_first_two_acts_with_150_gold() {
    let mut sim = ironclad("TEAM0");
    sim.g.players[0].gold = 149;
    assert!(!allowed(&sim, EventId::TeaMaster));
    sim.g.players[0].gold = 150;
    assert!(allowed(&sim, EventId::TeaMaster));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::TeaMaster));
    sim.g.act_index = 2;
    assert!(!allowed(&sim, EventId::TeaMaster));
}

#[test]
fn tea_master_sells_bone_tea_for_50_and_ember_tea_for_150() {
    for (idx, cost, relic) in [(0u16, 50, RelicId::BoneTea), (1, 150, RelicId::EmberTea), (2, 0, RelicId::TeaOfDiscourtesy)] {
        let mut sim = ironclad("TEAM1");
        sim.g.players[0].gold = 170;
        sim.debug_enter_event(EventId::TeaMaster);
        assert_eq!(
            option_keys(&sim),
            ["TEA_MASTER.pages.INITIAL.options.BONE_TEA", "TEA_MASTER.pages.INITIAL.options.EMBER_TEA", "TEA_MASTER.pages.INITIAL.options.TEA_OF_DISCOURTESY"]
        );
        assert_eq!((event::var_int(&sim.g, "BoneTeaCost"), event::var_int(&sim.g, "EmberTeaCost")), (50, 150));
        sel(&mut sim, idx);
        assert_eq!(sim.g.players[0].gold, 170 - cost);
        assert_eq!(relic_ids(&sim), [relic]);
        assert_eq!(sim.context(), Context::Map);
    }
}

#[test]
fn tea_master_locks_teas_the_player_cannot_afford() {
    let mut sim = ironclad("TEAM2");
    sim.g.players[0].gold = 149;
    sim.debug_enter_event(EventId::TeaMaster);
    assert_eq!(
        option_keys(&sim),
        ["TEA_MASTER.pages.INITIAL.options.BONE_TEA", "TEA_MASTER.pages.INITIAL.options.EMBER_TEA_LOCKED", "TEA_MASTER.pages.INITIAL.options.TEA_OF_DISCOURTESY"]
    );
    assert_eq!(locked(&sim), [false, true, false]);

    let mut sim = ironclad("TEAM2");
    sim.g.players[0].gold = 49;
    sim.debug_enter_event(EventId::TeaMaster);
    assert_eq!(locked(&sim), [true, true, false]);
    assert_eq!(option_keys(&sim)[0], "TEA_MASTER.pages.INITIAL.options.BONE_TEA_LOCKED");
}

// ------------------------------------------------------------------ TheFutureOfPotions

fn potion_of(sim: &Sim, rarity: PotionRarity) -> PotionId {
    relic_bag::potion_options(&sim.g, PlayerId::P0, &[]).into_iter().find(|p| p.def().rarity == rarity).expect("a potion of that rarity")
}

#[test]
fn the_future_of_potions_is_allowed_with_two_potions() {
    let mut sim = ironclad("FUTURE0");
    assert!(!allowed(&sim, EventId::TheFutureOfPotions));
    give_potions(&mut sim, &[PotionId::FirePotion]);
    assert!(!allowed(&sim, EventId::TheFutureOfPotions));
    give_potions(&mut sim, &[PotionId::BlockPotion]);
    assert!(allowed(&sim, EventId::TheFutureOfPotions));
}

#[test]
fn the_future_of_potions_trades_a_potion_for_upgraded_cards_of_its_rarity() {
    for pick in 0..3usize {
        let mut sim = ironclad("FUTURE1");
        let belt = [potion_of(&sim, PotionRarity::Common), potion_of(&sim, PotionRarity::Uncommon), potion_of(&sim, PotionRarity::Rare)];
        give_potions(&mut sim, &belt);
        let rarities = [CardRarity::Common, CardRarity::Uncommon, CardRarity::Rare];
        // One roll per potion, in belt order; common potions never roll a Power.
        let mut rng = event_rng(&sim, EventId::TheFutureOfPotions);
        let types: Vec<CardType> = (0..3)
            .map(|i| {
                let list: &[CardType] = if i == 0 { &[CardType::Attack, CardType::Skill] } else { &[CardType::Attack, CardType::Skill, CardType::Power] };
                rng.next_item(list).unwrap()
            })
            .collect();
        let n = sim.g.players[0].deck.len();
        sim.debug_enter_event(EventId::TheFutureOfPotions);
        assert_eq!(option_keys(&sim), vec!["THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION"; 3]);
        assert!(!sim.g.players[0].can_remove_potions);
        sel(&mut sim, pick as u16);
        assert_eq!(potion_ids(&sim), belt.iter().copied().filter(|p| *p != belt[pick]).collect::<Vec<_>>());
        let items = reward_items(&sim);
        assert_eq!(items.len(), 1);
        let ChoiceItem::CardPack(pack) = &items[0] else { panic!("expected a card reward") };
        assert_eq!(pack.len(), 3);
        for (i, c) in pack.iter().enumerate() {
            let card = sim.g.card(*c);
            assert_eq!(card.id.def().pool, Some(CardPoolId::IroncladCardPool));
            assert_eq!(card.rarity(), rarities[pick]);
            assert_eq!(card.ty(), types[pick]);
            // UpgradeCardsInReward
            assert_eq!(card.upgrade, 1, "{:?} is not upgraded", card.id);
            assert!(!pack[..i].iter().any(|o| sim.g.card(*o).id == card.id));
        }
        let taken = sim.g.card(pack[1]).id;
        sel(&mut sim, 0);
        assert_eq!(kind(&sim), SelectKind::CardReward);
        sel(&mut sim, 1);
        assert_eq!(sim.context(), Context::Map);
        assert_eq!(sim.g.players[0].deck.len(), n + 1);
        let last = *sim.g.players[0].deck.last().unwrap();
        assert_eq!((sim.g.card(last).id, sim.g.card(last).upgrade), (taken, 1));
        assert!(sim.g.players[0].can_remove_potions);
    }
}

#[test]
fn the_future_of_potions_offers_at_most_three_potions() {
    let mut sim = ironclad("FUTURE2");
    sim.g.players[0].potions.push(None);
    give_potions(&mut sim, &[PotionId::FirePotion, PotionId::BlockPotion, PotionId::FoulPotion, PotionId::FirePotion]);
    sim.debug_enter_event(EventId::TheFutureOfPotions);
    assert_eq!(option_keys(&sim).len(), 3);

    let mut sim = ironclad("FUTURE2");
    give_potions(&mut sim, &[PotionId::FirePotion, PotionId::BlockPotion]);
    sim.debug_enter_event(EventId::TheFutureOfPotions);
    assert_eq!(option_keys(&sim).len(), 2);
    // The reward can be skipped; the potion is gone either way.
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(potion_ids(&sim), [PotionId::FirePotion]);
}

// ------------------------------------------------------------------ TheLanternKey

#[test]
fn the_lantern_key_return_the_key_gives_100_gold() {
    let mut sim = ironclad("LANTERN1");
    sim.g.players[0].gold = 7;
    let deck = deck_ids(&sim);
    sim.debug_enter_event(EventId::TheLanternKey);
    assert_eq!(option_keys(&sim), ["THE_LANTERN_KEY.pages.INITIAL.options.RETURN_THE_KEY", "THE_LANTERN_KEY.pages.INITIAL.options.KEEP_THE_KEY"]);
    assert_eq!(event::var_int(&sim.g, "Gold"), 100);
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 107);
    assert_eq!(deck_ids(&sim), deck);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn the_lantern_key_keep_the_key_fights_the_knight_for_the_key() {
    let mut sim = ironclad("LANTERN2");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0); 5]);
    sim.debug_enter_event(EventId::TheLanternKey);
    sel(&mut sim, 1);
    assert_eq!(page(&sim), "THE_LANTERN_KEY.pages.KEEP_THE_KEY.description");
    assert_eq!(option_keys(&sim), ["THE_LANTERN_KEY.pages.KEEP_THE_KEY.options.FIGHT"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(sim.g.combat().encounter, Some(EncounterId::MysteriousKnightEventEncounter));
    let e = enemy(&sim, 0);
    assert_eq!(sim.g.monster(e).id, MonsterId::MysteriousKnight);
    assert_eq!(sim.g.combat().enemies.len(), 1);
    sim.g.creatures[e.0 as usize].hp = 1;
    sim.g.creatures[e.0 as usize].block = 0;
    play(&mut sim, CardId::StrikeIronclad, Some(e));
    let items = reward_items(&sim);
    let idx = items
        .iter()
        .position(|i| matches!(i, ChoiceItem::Card(c) if sim.g.card(*c).id == CardId::LanternKey))
        .expect("the Lantern Key is among the rewards");
    sel(&mut sim, idx as u16);
    assert_eq!(count(&sim, CardId::LanternKey), 1);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ TheLegendsWereTrue

#[test]
fn the_legends_were_true_is_allowed_in_act_1_with_10_hp_and_a_deck() {
    let mut sim = ironclad("LEGENDS0");
    set_hp(&mut sim, 10, 80);
    assert!(allowed(&sim, EventId::TheLegendsWereTrue));
    set_hp(&mut sim, 9, 80);
    assert!(!allowed(&sim, EventId::TheLegendsWereTrue));
    set_hp(&mut sim, 50, 80);
    sim.g.act_index = 1;
    assert!(!allowed(&sim, EventId::TheLegendsWereTrue));
    sim.g.act_index = 0;
    set_deck(&mut sim, &[]);
    assert!(!allowed(&sim, EventId::TheLegendsWereTrue));
}

#[test]
fn the_legends_were_true_nab_the_map_adds_spoils_map() {
    let mut sim = ironclad("LEGENDS1");
    set_hp(&mut sim, 50, 80);
    let n = sim.g.players[0].deck.len();
    sim.debug_enter_event(EventId::TheLegendsWereTrue);
    assert_eq!(
        option_keys(&sim),
        ["THE_LEGENDS_WERE_TRUE.pages.INITIAL.options.NAB_THE_MAP", "THE_LEGENDS_WERE_TRUE.pages.INITIAL.options.SLOWLY_FIND_AN_EXIT"]
    );
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(*deck_ids(&sim).last().unwrap(), CardId::SpoilsMap);
    assert_eq!(hp_of(&sim), (50, 80));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn the_legends_were_true_slowly_find_an_exit_costs_8_hp_for_a_potion() {
    let mut sim = ironclad("LEGENDS2");
    set_hp(&mut sim, 50, 80);
    let expected = sim.g.players[0].rngs[PStream::Rewards as usize].clone().next_item(&relic_bag::potion_options(&sim.g, PlayerId::P0, &[])).unwrap();
    sim.debug_enter_event(EventId::TheLegendsWereTrue);
    assert_eq!(event::var_int(&sim.g, "Damage"), 8);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (42, 80));
    assert_eq!(reward_items(&sim), [ChoiceItem::Potion(expected)]);
    sel(&mut sim, 0);
    assert_eq!(potion_ids(&sim), [expected]);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ ThisOrThat

#[test]
fn this_or_that_plain_costs_6_hp_for_41_to_68_gold() {
    let mut sim = ironclad("THISTHAT1");
    set_hp(&mut sim, 50, 80);
    sim.g.players[0].gold = 3;
    let gold = event_rng(&sim, EventId::ThisOrThat).next_int_range(41, 69);
    assert!((41..=68).contains(&gold));
    sim.debug_enter_event(EventId::ThisOrThat);
    assert_eq!(option_keys(&sim), ["THIS_OR_THAT.pages.INITIAL.options.PLAIN", "THIS_OR_THAT.pages.INITIAL.options.ORNATE"]);
    assert_eq!((event::var_int(&sim.g, "HpLoss"), event::var_int(&sim.g, "Gold")), (6, gold));
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (44, 80));
    assert_eq!(sim.g.players[0].gold, 3 + gold);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn this_or_that_ornate_gives_a_relic_and_clumsy() {
    let mut sim = ironclad("THISTHAT2");
    set_hp(&mut sim, 50, 80);
    let expected = next_relics(&sim, 1);
    let n = sim.g.players[0].deck.len();
    sim.debug_enter_event(EventId::ThisOrThat);
    sel(&mut sim, 1);
    assert_eq!(relic_ids(&sim), expected);
    assert_eq!(count(&sim, CardId::Clumsy), 1);
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ TrashHeap

#[test]
fn trash_heap_is_allowed_above_5_hp() {
    let mut sim = ironclad("TRASH0");
    set_hp(&mut sim, 5, 80);
    assert!(!allowed(&sim, EventId::TrashHeap));
    set_hp(&mut sim, 6, 80);
    assert!(allowed(&sim, EventId::TrashHeap));
}

#[test]
fn trash_heap_dive_in_costs_8_hp_for_one_of_five_relics() {
    let mut sim = ironclad("TRASH1");
    set_hp(&mut sim, 50, 80);
    let relics = [RelicId::DarkstonePeriapt, RelicId::DreamCatcher, RelicId::HandDrill, RelicId::MawBank, RelicId::TheBoot];
    let expected = event_rng(&sim, EventId::TrashHeap).next_item(&relics).unwrap();
    sim.debug_enter_event(EventId::TrashHeap);
    assert_eq!(option_keys(&sim), ["TRASH_HEAP.pages.INITIAL.options.DIVE_IN", "TRASH_HEAP.pages.INITIAL.options.GRAB"]);
    assert_eq!((event::var_int(&sim.g, "HpLoss"), event::var_int(&sim.g, "Gold")), (8, 100));
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (42, 80));
    assert_eq!(relic_ids(&sim), [expected]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn trash_heap_grab_gives_100_gold_and_one_of_ten_cards() {
    let mut sim = ironclad("TRASH2");
    set_hp(&mut sim, 50, 80);
    sim.g.players[0].gold = 1;
    let cards = [
        CardId::Caltrops,
        CardId::Clash,
        CardId::Distraction,
        CardId::DualWield,
        CardId::Entrench,
        CardId::HelloWorld,
        CardId::Outmaneuver,
        CardId::Rebound,
        CardId::RipAndTear,
        CardId::Stack,
    ];
    let expected = event_rng(&sim, EventId::TrashHeap).next_item(&cards).unwrap();
    let mut deck = deck_ids(&sim);
    sim.debug_enter_event(EventId::TrashHeap);
    sel(&mut sim, 1);
    assert_eq!(sim.g.players[0].gold, 101);
    deck.push(expected);
    assert_eq!(deck_ids(&sim), deck);
    assert_eq!(hp_of(&sim), (50, 80));
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ UnrestSite

#[test]
fn unrest_site_is_allowed_at_70_percent_hp_or_less() {
    let mut sim = ironclad("UNREST0");
    set_hp(&mut sim, 56, 80);
    assert!(allowed(&sim, EventId::UnrestSite));
    set_hp(&mut sim, 57, 80);
    assert!(!allowed(&sim, EventId::UnrestSite));
    // 0.70 * 75 = 52.5
    set_hp(&mut sim, 52, 75);
    assert!(allowed(&sim, EventId::UnrestSite));
    set_hp(&mut sim, 53, 75);
    assert!(!allowed(&sim, EventId::UnrestSite));
}

#[test]
fn unrest_site_rest_heals_fully_and_adds_poor_sleep() {
    let mut sim = ironclad("UNREST1");
    set_hp(&mut sim, 33, 80);
    let n = sim.g.players[0].deck.len();
    sim.debug_enter_event(EventId::UnrestSite);
    assert_eq!(option_keys(&sim), ["UNREST_SITE.pages.INITIAL.options.REST", "UNREST_SITE.pages.INITIAL.options.KILL"]);
    assert_eq!((event::var_int(&sim.g, "Heal"), event::var_int(&sim.g, "MaxHpLoss")), (47, 8));
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (80, 80));
    assert_eq!(count(&sim, CardId::PoorSleep), 1);
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn unrest_site_kill_loses_8_max_hp_for_a_relic() {
    let mut sim = ironclad("UNREST2");
    set_hp(&mut sim, 33, 80);
    let expected = next_relics(&sim, 1);
    sim.debug_enter_event(EventId::UnrestSite);
    sel(&mut sim, 1);
    assert_eq!(relic_ids(&sim), expected);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(count(&sim, CardId::PoorSleep), 0);
    // 80 - 8, unless the relic itself changes max HP on pickup.
    if !expected[0].def().upon_pickup {
        assert_eq!(hp_of(&sim), (33, 72));
    }
}

// ------------------------------------------------------------------ WarHistorianRepy

fn repy(seed: &str, keys: usize) -> Sim {
    let mut sim = ironclad(seed);
    let mut deck = vec![(CardId::StrikeIronclad, 0), (CardId::Bash, 0)];
    for _ in 0..keys {
        deck.insert(1, (CardId::LanternKey, 0));
    }
    set_deck(&mut sim, &deck);
    sim
}

fn chest_rewards(sim: &Sim) {
    let items = reward_items(sim);
    assert_eq!(items.len(), 4);
    assert!(matches!(items[0], ChoiceItem::Potion(_)));
    assert!(matches!(items[1], ChoiceItem::Potion(_)));
    assert!(matches!(items[2], ChoiceItem::Relic(_)));
    assert!(matches!(items[3], ChoiceItem::Relic(_)));
}

#[test]
fn war_historian_repy_never_appears_on_its_own() {
    let sim = repy("REPY0", 1);
    assert!(!allowed(&sim, EventId::WarHistorianRepy));
}

#[test]
fn war_historian_repy_unlock_cage_spends_the_key_on_history_course() {
    let mut sim = repy("REPY1", 1);
    sim.debug_enter_event(EventId::WarHistorianRepy);
    assert_eq!(
        option_keys(&sim),
        ["WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CAGE", "WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CHEST"]
    );
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), [RelicId::HistoryCourse]);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::Bash]);
}

#[test]
fn war_historian_repy_unlock_chest_offers_two_potions_and_two_relics() {
    let mut sim = repy("REPY2", 1);
    sim.debug_enter_event(EventId::WarHistorianRepy);
    sel(&mut sim, 1);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::Bash]);
    chest_rewards(&sim);
    let ChoiceItem::Relic(first) = reward_items(&sim)[2] else { unreachable!() };
    sel(&mut sim, 2);
    assert_eq!(relic_ids(&sim), [first]);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
    assert!(!has_relic(&sim, RelicId::HistoryCourse));
}

#[test]
fn war_historian_repy_a_second_key_opens_the_other_lock_too() {
    // Cage first, then the chest.
    let mut sim = repy("REPY3", 2);
    sim.debug_enter_event(EventId::WarHistorianRepy);
    sel(&mut sim, 0);
    assert_eq!(relic_ids(&sim), [RelicId::HistoryCourse]);
    assert_eq!(count(&sim, CardId::LanternKey), 1);
    assert_eq!(page(&sim), "WAR_HISTORIAN_REPY.pages.UNLOCK_CAGE.description");
    assert_eq!(option_keys(&sim), ["WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CHEST"]);
    sel(&mut sim, 0);
    assert_eq!(count(&sim, CardId::LanternKey), 0);
    chest_rewards(&sim);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);

    // Chest first, then the cage.
    let mut sim = repy("REPY3", 2);
    sim.debug_enter_event(EventId::WarHistorianRepy);
    sel(&mut sim, 1);
    chest_rewards(&sim);
    sim.step(Action::Skip);
    assert_eq!(page(&sim), "WAR_HISTORIAN_REPY.pages.UNLOCK_CHEST.description");
    assert_eq!(option_keys(&sim), ["WAR_HISTORIAN_REPY.pages.INITIAL.options.UNLOCK_CAGE"]);
    assert_eq!(count(&sim, CardId::LanternKey), 1);
    assert!(sim.g.players[0].relics.is_empty());
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), [RelicId::HistoryCourse]);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::Bash]);
}

// ------------------------------------------------------------------ WaterloggedScriptorium

#[test]
fn waterlogged_scriptorium_is_allowed_with_55_gold() {
    let mut sim = ironclad("SCRIPT0");
    sim.g.players[0].gold = 54;
    assert!(!allowed(&sim, EventId::WaterloggedScriptorium));
    sim.g.players[0].gold = 55;
    assert!(allowed(&sim, EventId::WaterloggedScriptorium));
}

#[test]
fn waterlogged_scriptorium_bloody_ink_gains_6_max_hp() {
    let mut sim = ironclad("SCRIPT1");
    set_hp(&mut sim, 50, 80);
    sim.g.players[0].gold = 120;
    sim.debug_enter_event(EventId::WaterloggedScriptorium);
    assert_eq!(
        option_keys(&sim),
        [
            "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.BLOODY_INK",
            "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.TENTACLE_QUILL",
            "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.PRICKLY_SPONGE"
        ]
    );
    let v = |k: &str| event::var_int(&sim.g, k);
    assert_eq!((v("MaxHp"), v("Gold"), v("PricklySpongeGold"), v("Cards")), (6, 55, 99, 2));
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (56, 86));
    assert_eq!(sim.g.players[0].gold, 120);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn waterlogged_scriptorium_tentacle_quill_enchants_one_card_for_55_gold() {
    let mut sim = ironclad("SCRIPT2");
    sim.g.players[0].gold = 120;
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Decay, 0)]);
    sim.debug_enter_event(EventId::WaterloggedScriptorium);
    sel(&mut sim, 1);
    assert_eq!(sim.g.players[0].gold, 65);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::DefendIronclad, CardId::Bash]);
    pick_card(&mut sim, CardId::DefendIronclad);
    assert_eq!(sim.context(), Context::Map);
    let got: Vec<_> = deck.iter().map(|c| enchantment_of(&sim, *c)).collect();
    assert_eq!(got, [None, Some((EnchantmentId::Steady, 1)), None, None]);
}

#[test]
fn waterlogged_scriptorium_prickly_sponge_enchants_two_cards_for_99_gold() {
    let mut sim = ironclad("SCRIPT3");
    sim.g.players[0].gold = 120;
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Decay, 0)]);
    sim.debug_enter_event(EventId::WaterloggedScriptorium);
    sel(&mut sim, 2);
    assert_eq!(sim.g.players[0].gold, 21);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    pick_card(&mut sim, CardId::StrikeIronclad);
    assert_eq!(sim.context(), Context::Map);
    let got: Vec<_> = deck.iter().map(|c| enchantment_of(&sim, *c)).collect();
    assert_eq!(got, [Some((EnchantmentId::Steady, 1)), None, Some((EnchantmentId::Steady, 1)), None]);
}

#[test]
fn waterlogged_scriptorium_locks_what_the_player_cannot_afford() {
    let mut sim = ironclad("SCRIPT4");
    sim.g.players[0].gold = 98;
    sim.debug_enter_event(EventId::WaterloggedScriptorium);
    assert_eq!(locked(&sim), [false, false, true]);
    assert_eq!(option_keys(&sim)[2], "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.PRICKLY_SPONGE_LOCKED");

    let mut sim = ironclad("SCRIPT4");
    sim.g.players[0].gold = 54;
    sim.debug_enter_event(EventId::WaterloggedScriptorium);
    assert_eq!(locked(&sim), [false, true, true]);
    assert_eq!(option_keys(&sim)[1], "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.TENTACLE_QUILL_LOCKED");
}

// ------------------------------------------------------------------ WelcomeToWongos

fn shop_ok(_: &Game, r: RelicId) -> bool {
    r.def().allowed_in_shops
}

/// The featured (rare) relic and the bargain-bin (common) relic that would follow it.
fn wongo_relics(sim: &Sim) -> (RelicId, RelicId) {
    let mut g = sim.g.clone();
    let featured = relic_bag::pull_next_relic_from_front_filtered(&mut g, PlayerId::P0, RelicRarity::Rare, &shop_ok);
    let bargain = relic_bag::pull_next_relic_from_front_filtered(&mut g, PlayerId::P0, RelicRarity::Common, &shop_ok);
    assert_eq!(featured.def().rarity, RelicRarity::Rare);
    assert_eq!(bargain.def().rarity, RelicRarity::Common);
    assert!(featured.def().allowed_in_shops && bargain.def().allowed_in_shops);
    (featured, bargain)
}

#[test]
fn welcome_to_wongos_is_allowed_in_act_2_with_100_gold() {
    let mut sim = ironclad("WONGO0");
    sim.g.players[0].gold = 100;
    assert!(!allowed(&sim, EventId::WelcomeToWongos));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::WelcomeToWongos));
    sim.g.players[0].gold = 99;
    assert!(!allowed(&sim, EventId::WelcomeToWongos));
    sim.g.players[0].gold = 500;
    sim.g.act_index = 2;
    assert!(!allowed(&sim, EventId::WelcomeToWongos));
}

#[test]
fn welcome_to_wongos_sells_three_things() {
    for (idx, cost) in [(0u16, 100), (1, 200), (2, 300)] {
        let mut sim = ironclad("WONGO1");
        sim.g.players[0].gold = 350;
        let (featured, bargain) = wongo_relics(&sim);
        sim.debug_enter_event(EventId::WelcomeToWongos);
        assert_eq!(
            options(&sim),
            [
                ("WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN".to_string(), false, None),
                ("WELCOME_TO_WONGOS.pages.INITIAL.options.FEATURED_ITEM".to_string(), false, Some(featured)),
                ("WELCOME_TO_WONGOS.pages.INITIAL.options.MYSTERY_BOX".to_string(), false, None),
                ("WELCOME_TO_WONGOS.pages.INITIAL.options.LEAVE".to_string(), false, None),
            ]
        );
        let v = |k: &str| event::var_int(&sim.g, k);
        assert_eq!((v("BargainBinCost"), v("FeaturedItemCost"), v("MysteryBoxCost")), (100, 200, 300));
        assert_eq!((v("MysteryBoxRelicCount"), v("MysteryBoxCombatCount")), (3, 5));
        sel(&mut sim, idx);
        assert_eq!(sim.context(), Context::Map);
        let want = [bargain, featured, RelicId::WongosMysteryTicket][idx as usize];
        assert_eq!(relic_ids(&sim), [want]);
        // No badge without 2000 points; the relic's own pickup effect may move gold.
        if !want.def().upon_pickup {
            assert_eq!(sim.g.players[0].gold, 350 - cost);
        }
        // The featured relic left the grab bag even when it was not bought.
        assert!(!sim.g.players[0].relic_bag.contains(featured));
    }
}

#[test]
fn welcome_to_wongos_leave_downgrades_a_random_upgraded_card() {
    let mut sim = ironclad("WONGO2");
    sim.g.players[0].gold = 350;
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::DefendIronclad, 0), (CardId::Bash, 1), (CardId::Anger, 1)]);
    let lost = event_rng(&sim, EventId::WelcomeToWongos).next_item(&[deck[0], deck[2], deck[3]]).unwrap();
    sim.debug_enter_event(EventId::WelcomeToWongos);
    sel(&mut sim, 3);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 350);
    assert!(sim.g.players[0].relics.is_empty());
    for c in &deck {
        let want = if *c == lost || *c == deck[1] { 0 } else { 1 };
        assert_eq!(sim.g.card(*c).upgrade, want);
    }
}

#[test]
fn welcome_to_wongos_locks_what_the_player_cannot_afford() {
    let mut sim = ironclad("WONGO3");
    sim.g.players[0].gold = 199;
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0)]);
    sim.debug_enter_event(EventId::WelcomeToWongos);
    assert_eq!(
        option_keys(&sim),
        [
            "WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN",
            "WELCOME_TO_WONGOS.pages.INITIAL.options.FEATURED_ITEM_LOCKED",
            "WELCOME_TO_WONGOS.pages.INITIAL.options.MYSTERY_BOX_LOCKED",
            "WELCOME_TO_WONGOS.pages.INITIAL.options.LEAVE"
        ]
    );
    assert_eq!(locked(&sim), [false, true, true, false]);
    // Leaving without an upgraded card changes nothing.
    sel(&mut sim, 3);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_upgrades(&sim), [0]);

    let mut sim = ironclad("WONGO3");
    sim.g.players[0].gold = 99;
    sim.debug_enter_event(EventId::WelcomeToWongos);
    assert_eq!(locked(&sim), [true, true, true, false]);
    assert_eq!(option_keys(&sim)[0], "WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN_LOCKED");
}

// ------------------------------------------------------------------ WhisperingHollow

#[test]
fn whispering_hollow_is_allowed_with_44_gold() {
    let mut sim = ironclad("HOLLOW0");
    sim.g.players[0].gold = 43;
    assert!(!allowed(&sim, EventId::WhisperingHollow));
    sim.g.players[0].gold = 44;
    assert!(allowed(&sim, EventId::WhisperingHollow));
}

#[test]
fn whispering_hollow_gold_buys_two_potions_for_26_to_44_gold() {
    let mut sim = ironclad("HOLLOW1");
    sim.g.players[0].gold = 100;
    let cost = 35 + event_rng(&sim, EventId::WhisperingHollow).next_int_range(-9, 10);
    assert!((26..=44).contains(&cost));
    sim.debug_enter_event(EventId::WhisperingHollow);
    assert_eq!(option_keys(&sim), ["WHISPERING_HOLLOW.pages.INITIAL.options.GOLD", "WHISPERING_HOLLOW.pages.INITIAL.options.HUG"]);
    assert_eq!((event::var_int(&sim.g, "Gold"), event::var_int(&sim.g, "HpLoss")), (cost, 9));
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 100 - cost);
    let items = reward_items(&sim);
    assert_eq!(items.len(), 2);
    let want: Vec<PotionId> = items
        .iter()
        .map(|i| match i {
            ChoiceItem::Potion(p) => *p,
            other => panic!("expected a potion, got {other:?}"),
        })
        .collect();
    sel(&mut sim, 0);
    sel(&mut sim, 0);
    assert_eq!(potion_ids(&sim), want);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn whispering_hollow_hug_transforms_a_card_for_9_hp() {
    let mut sim = ironclad("HOLLOW2");
    sim.g.players[0].gold = 100;
    set_hp(&mut sim, 50, 80);
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    let mut rng = event_rng(&sim, EventId::WhisperingHollow);
    rng.next_int_range(-9, 10);
    let expected = rng.next_item(&transform_pool(&sim, deck[1])).unwrap();
    sim.debug_enter_event(EventId::WhisperingHollow);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    assert_eq!(hp_of(&sim), (50, 80));
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::DefendIronclad, expected]);
    assert_eq!(hp_of(&sim), (41, 80));
    assert_eq!(sim.g.players[0].gold, 100);
}

// ------------------------------------------------------------------ WoodCarvings

#[test]
fn wood_carvings_is_allowed_with_a_removable_basic_card() {
    let mut sim = ironclad("WOOD0");
    assert!(allowed(&sim, EventId::WoodCarvings));
    set_deck(&mut sim, &[(CardId::Anger, 0), (CardId::Decay, 0)]);
    assert!(!allowed(&sim, EventId::WoodCarvings));
    set_deck(&mut sim, &[(CardId::Anger, 0), (CardId::DefendIronclad, 0)]);
    assert!(allowed(&sim, EventId::WoodCarvings));
}

#[test]
fn wood_carvings_bird_and_torus_replace_a_basic_card() {
    for (idx, card) in [(0u16, CardId::Peck), (2, CardId::ToricToughness)] {
        let mut sim = ironclad("WOOD1");
        set_deck(&mut sim, &[(CardId::Anger, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::ShrugItOff, 0)]);
        sim.debug_enter_event(EventId::WoodCarvings);
        assert_eq!(
            option_keys(&sim),
            ["WOOD_CARVINGS.pages.INITIAL.options.BIRD", "WOOD_CARVINGS.pages.INITIAL.options.SNAKE", "WOOD_CARVINGS.pages.INITIAL.options.TORUS"]
        );
        sel(&mut sim, idx);
        assert_eq!(kind(&sim), SelectKind::DeckGeneric);
        // Only basic cards can be carved.
        assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::DefendIronclad]);
        pick_card(&mut sim, CardId::StrikeIronclad);
        assert_eq!(sim.context(), Context::Map);
        let mut got = deck_ids(&sim);
        let mut want = vec![CardId::Anger, CardId::DefendIronclad, CardId::ShrugItOff, card];
        got.sort_by_key(|c| c.sort_rank());
        want.sort_by_key(|c| c.sort_rank());
        assert_eq!(got, want);
    }
}

#[test]
fn wood_carvings_snake_enchants_a_card_with_slither() {
    let mut sim = ironclad("WOOD2");
    let deck = set_deck(&mut sim, &[(CardId::Anger, 0), (CardId::Whirlwind, 0), (CardId::DefendIronclad, 0), (CardId::Decay, 0)]);
    sim.debug_enter_event(EventId::WoodCarvings);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    // Not the X-cost card, not the curse.
    assert_eq!(choice_cards(&sim), [CardId::Anger, CardId::DefendIronclad]);
    pick_card(&mut sim, CardId::Anger);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[0]), Some((EnchantmentId::Slither, 1)));
    assert_eq!(deck_ids(&sim), [CardId::Anger, CardId::Whirlwind, CardId::DefendIronclad, CardId::Decay]);
}

#[test]
fn wood_carvings_snake_is_locked_without_a_candidate() {
    let mut sim = ironclad("WOOD3");
    set_deck(&mut sim, &[(CardId::Whirlwind, 0), (CardId::Decay, 0)]);
    sim.debug_enter_event(EventId::WoodCarvings);
    assert_eq!(
        option_keys(&sim),
        ["WOOD_CARVINGS.pages.INITIAL.options.BIRD", "WOOD_CARVINGS.pages.INITIAL.options.SNAKE_LOCKED", "WOOD_CARVINGS.pages.INITIAL.options.TORUS"]
    );
    assert_eq!(locked(&sim), [false, true, false]);
    // Without a basic card the bird carves nothing.
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::Whirlwind, CardId::Decay]);
}

// ------------------------------------------------------------------ ZenWeaver

#[test]
fn zen_weaver_is_allowed_with_125_gold() {
    let mut sim = ironclad("ZEN0");
    sim.g.players[0].gold = 124;
    assert!(!allowed(&sim, EventId::ZenWeaver));
    sim.g.players[0].gold = 125;
    assert!(allowed(&sim, EventId::ZenWeaver));
}

#[test]
fn zen_weaver_breathing_techniques_adds_two_enlightenments_for_50_gold() {
    let mut sim = ironclad("ZEN1");
    sim.g.players[0].gold = 260;
    let mut deck = deck_ids(&sim);
    sim.debug_enter_event(EventId::ZenWeaver);
    assert_eq!(
        option_keys(&sim),
        [
            "ZEN_WEAVER.pages.INITIAL.options.BREATHING_TECHNIQUES",
            "ZEN_WEAVER.pages.INITIAL.options.EMOTIONAL_AWARENESS",
            "ZEN_WEAVER.pages.INITIAL.options.ARACHNID_ACUPUNCTURE"
        ]
    );
    let v = |k: &str| event::var_int(&sim.g, k);
    assert_eq!((v("BreathingTechniquesCost"), v("EmotionalAwarenessCost"), v("ArachnidAcupunctureCost")), (50, 125, 250));
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 210);
    deck.extend([CardId::Enlightenment; 2]);
    assert_eq!(deck_ids(&sim), deck);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn zen_weaver_emotional_awareness_removes_a_card_for_125_gold() {
    let mut sim = ironclad("ZEN2");
    sim.g.players[0].gold = 260;
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::ZenWeaver);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    // The gold is paid after the removal.
    assert_eq!(sim.g.players[0].gold, 260);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 135);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::DefendIronclad]);
}

#[test]
fn zen_weaver_arachnid_acupuncture_removes_two_cards_for_250_gold() {
    let mut sim = ironclad("ZEN3");
    sim.g.players[0].gold = 260;
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::ZenWeaver);
    sel(&mut sim, 2);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    pick_card(&mut sim, CardId::StrikeIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 10);
    assert_eq!(deck_ids(&sim), [CardId::DefendIronclad]);
}

#[test]
fn zen_weaver_locks_what_the_player_cannot_afford() {
    let mut sim = ironclad("ZEN4");
    sim.g.players[0].gold = 249;
    sim.debug_enter_event(EventId::ZenWeaver);
    assert_eq!(
        option_keys(&sim),
        ["ZEN_WEAVER.pages.INITIAL.options.BREATHING_TECHNIQUES", "ZEN_WEAVER.pages.INITIAL.options.EMOTIONAL_AWARENESS", "ZEN_WEAVER.pages.INITIAL.options.LOCKED"]
    );
    assert_eq!(locked(&sim), [false, false, true]);

    // Breathing Techniques is never locked: it takes what gold there is.
    let mut sim = ironclad("ZEN4");
    sim.g.players[0].gold = 20;
    sim.debug_enter_event(EventId::ZenWeaver);
    assert_eq!(locked(&sim), [false, true, true]);
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 0);
    assert_eq!(count(&sim, CardId::Enlightenment), 2);
}
