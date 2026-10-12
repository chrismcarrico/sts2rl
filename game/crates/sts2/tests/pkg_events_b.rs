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
    sim.g.player.relics.clear();
    for p in sim.g.player.potions.iter_mut() {
        *p = None;
    }
    sim
}

fn ironclad(seed: &str) -> Sim {
    at_map(seed, CharacterId::Ironclad)
}

/// Replaces the deck with `cards` (id, upgrade level), in order.
fn set_deck(sim: &mut Sim, cards: &[(CardId, u8)]) -> Vec<CardUid> {
    let old = sim.g.player.deck.clone();
    sim.with_cx(|cx| core::cmd::card_pile::remove_from_deck(cx, &old));
    let mut out = Vec::new();
    for &(id, up) in cards {
        let uid = run::add_starting_card(&mut sim.g, id);
        for _ in 0..up {
            core::cmd::card::upgrade(&mut sim.g, uid);
        }
        out.push(uid);
    }
    out
}

fn deck_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.player.deck.iter().map(|c| sim.g.card(*c).id).collect()
}

fn deck_upgrades(sim: &Sim) -> Vec<u8> {
    sim.g.player.deck.iter().map(|c| sim.g.card(*c).upgrade).collect()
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
    sim.g.player.relics.iter().map(|r| r.id).collect()
}

fn has_relic(sim: &Sim, id: RelicId) -> bool {
    relic_ids(sim).contains(&id)
}

fn potion_ids(sim: &Sim) -> Vec<PotionId> {
    sim.g.player.potions.iter().flatten().map(|p| p.id).collect()
}

fn give_relics(sim: &mut Sim, relics: &[RelicId]) {
    for r in relics {
        add_relic_silently(&mut sim.g, *r);
    }
}

fn give_potions(sim: &mut Sim, potions: &[PotionId]) {
    for p in potions {
        assert!(add_potion_silently(&mut sim.g, *p));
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
            ChoiceItem::EventOption { key, locked, relic } => (key.clone(), *locked, *relic),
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
    Rng::new(run::event_seed(&sim.g, id))
}

/// The relic the next `PullNextRelicFromFront` will return.
fn next_relics(sim: &Sim, n: usize) -> Vec<RelicId> {
    let mut g = sim.g.clone();
    (0..n).map(|_| relic_bag::pull_next_relic_from_front(&mut g)).collect()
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
    sim.g.player.gold = 99;
    assert!(!allowed(&sim, EventId::MorphicGrove));
    sim.g.player.gold = 100;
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
    sim.g.player.gold = 120;
    sim.debug_enter_event(EventId::MorphicGrove);
    assert_eq!(page(&sim), "MORPHIC_GROVE.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["MORPHIC_GROVE.pages.INITIAL.options.GROUP", "MORPHIC_GROVE.pages.INITIAL.options.LONER"]);
    assert_eq!(event::var_int(&sim.g, "MaxHp"), 5);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (55, 85));
    assert_eq!(sim.g.player.gold, 120);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn morphic_grove_group_takes_all_gold_and_transforms_two_cards() {
    let mut sim = ironclad("GROVE2");
    sim.g.player.gold = 137;
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::DefendIronclad, 0), (CardId::Anger, 0)]);
    let mut rng = event_rng(&sim, EventId::MorphicGrove);
    let e1 = rng.next_item(&transform_pool(&sim, deck[1])).unwrap();
    let e2 = rng.next_item(&transform_pool(&sim, deck[3])).unwrap();
    sim.debug_enter_event(EventId::MorphicGrove);
    sel(&mut sim, 0);
    assert_eq!(sim.g.player.gold, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    pick_card(&mut sim, CardId::Anger);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.player.gold, 0);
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
    let items: Vec<PotionId> = relic_bag::potion_options(&sim.g, &[]).into_iter().filter(|p| p.def().rarity == PotionRarity::Uncommon).collect();
    assert!(items.len() > 3);
    let expected = sim.g.player_rngs[PStream::Rewards as usize].clone().next_item(&items).unwrap();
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
    let n = sim.g.player.deck.len();
    let gold = event_rng(&sim, EventId::PunchOff).next_int_range(91, 99);
    sim.debug_enter_event(EventId::PunchOff);
    assert_eq!(option_keys(&sim), ["PUNCH_OFF.pages.INITIAL.options.NAB", "PUNCH_OFF.pages.INITIAL.options.I_CAN_TAKE_THEM"]);
    assert_eq!(event::var_int(&sim.g, "Gold"), gold);
    assert!((91..=98).contains(&gold));
    sel(&mut sim, 0);
    assert_eq!(count(&sim, CardId::Injury), 1);
    assert_eq!(sim.g.player.deck.len(), n + 1);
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
    let gold_before = sim.g.player.gold;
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
    assert_eq!(sim.g.player.gold, gold_before);
}

// ------------------------------------------------------------------ RanwidTheElder

fn ranwid(seed: &str) -> Sim {
    let mut sim = ironclad(seed);
    sim.g.act_index = 1;
    sim.g.player.gold = 150;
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
    sim.g.player.gold = 99;
    assert!(!allowed(&sim, EventId::RanwidTheElder));
    sim.g.player.gold = 100;
    assert!(allowed(&sim, EventId::RanwidTheElder));
    let potions = sim.g.player.potions.clone();
    for p in sim.g.player.potions.iter_mut() {
        *p = None;
    }
    assert!(!allowed(&sim, EventId::RanwidTheElder));
    sim.g.player.potions = potions;
    // A starter relic is not tradable.
    sim.g.player.relics.truncate(1);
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
    assert!(!sim.g.player.can_remove_potions);
    assert!(!sim.legal_actions().iter().any(|a| matches!(a, Action::DiscardPotion { .. })));
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    let kept = if potion == PotionId::FirePotion { PotionId::BlockPotion } else { PotionId::FirePotion };
    assert_eq!(potion_ids(&sim), [kept]);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood, RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar, expected[0]]);
    assert_eq!(sim.g.player.gold, 150);
    assert!(sim.g.player.can_remove_potions);
}

#[test]
fn ranwid_gold_pays_100_for_a_relic() {
    let mut sim = ranwid("RANWID2");
    let expected = next_relics(&sim, 1);
    sim.debug_enter_event(EventId::RanwidTheElder);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.player.gold, 50);
    assert_eq!(potion_ids(&sim).len(), 2);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood, RelicId::Anchor, RelicId::Akabeko, RelicId::ArtOfWar, expected[0]]);
    assert!(sim.g.player.can_remove_potions);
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
    assert_eq!(sim.g.player.gold, 150);
    assert!(sim.g.player.can_remove_potions);
}

#[test]
fn ranwid_locks_the_potion_and_relic_options_without_them() {
    let mut sim = ironclad("RANWID4");
    give_relics(&mut sim, &[RelicId::BurningBlood]);
    sim.g.player.gold = 30;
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
    assert_eq!(sim.g.player.gold, 0);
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
    assert_eq!(sim.g.player.deck, deck);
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
    sim.g.player.relics.pop();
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
            assert!(!sim.g.run().player_bag.contains(*r) || r.def().stackable);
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
    let bag = sim.g.run().player_bag.clone();
    sim.debug_enter_event(EventId::RelicTrader);
    assert_eq!(option_keys(&sim), ["PROCEED"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), [RelicId::BurningBlood]);
    // `NewRelics` was never generated.
    assert_eq!(sim.g.run().player_bag, bag);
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
