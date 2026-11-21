//! Package `events-ancient`, the bespoke events: `TheArchitect`, `TinkerTime`, `Trial`,
//! `EndlessConveyor`, `FakeMerchant`, `CrystalSphere`.

mod common;
#[allow(unused_imports)]
use common::*;
use sts2::core::dotnet::{Dec, Rng};
use sts2::core::exec::ChoiceItem;
use sts2::core::map::MapPointType;
use sts2::core::registry::event_b;
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::run::types::Phase;
use sts2::core::run::{self, relic_bag};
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

fn count(sim: &Sim, id: CardId) -> usize {
    deck_ids(sim).iter().filter(|c| **c == id).count()
}

fn upgrades(sim: &Sim) -> i32 {
    sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).upgrade as i32).sum()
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

fn potion_ids(sim: &Sim) -> Vec<PotionId> {
    sim.g.players[0].potions.iter().flatten().map(|p| p.id).collect()
}

fn sel(sim: &mut Sim, idx: u16) {
    sim.step(Action::Select { idx });
}

fn kind(sim: &Sim) -> SelectKind {
    match sim.context() {
        Context::Choice(k) => k,
        other => panic!("expected a choice, got {other:?}"),
    }
}

/// The current event page's description key.
fn page(sim: &Sim) -> String {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    req.page.clone().expect("page key")
}

/// The current event page's options: (key, locked).
fn options(sim: &Sim) -> Vec<(String, bool)> {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    assert_eq!(req.kind, SelectKind::Event);
    req.items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { key, locked, .. } => (key.clone(), *locked),
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

fn option_keys(sim: &Sim) -> Vec<String> {
    options(sim).into_iter().map(|o| o.0).collect()
}

fn items(sim: &Sim) -> Vec<ChoiceItem> {
    sim.pending_choice().expect("a pending choice").0.items.clone()
}

fn allowed(sim: &Sim, id: EventId) -> bool {
    event_b(id).is_allowed(&sim.g)
}

/// The event's own Rng as it currently stands.
fn event_rng(sim: &Sim) -> Rng {
    sim.g.run().event.as_ref().expect("event").rng.clone()
}

fn event_state(sim: &Sim) -> [i32; 8] {
    sim.g.run().event.as_ref().expect("event").state
}

fn event_var(sim: &Sim, key: &str) -> Dec {
    run::event::var(&sim.g, key)
}

/// Answers every pending choice with its first legal action until the run is back on the map.
fn settle(sim: &mut Sim) {
    let mut guard = 0;
    while matches!(sim.context(), Context::Choice(_)) {
        let a = sim.legal_actions()[0];
        sim.step(a);
        guard += 1;
        assert!(guard < 500, "choices never settle");
    }
}

// ------------------------------------------------------------------ TinkerTime

// `MadScience` slots and discriminants (crates/sts2-content-cards-shared/src/mad_science.rs).
const TINKER_TIME_TYPE: usize = 0;
const TINKER_TIME_RIDER: usize = 1;

fn type_key(t: CardType) -> &'static str {
    match t {
        CardType::Attack => "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.ATTACK",
        CardType::Skill => "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.SKILL",
        CardType::Power => "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.POWER",
        _ => unreachable!(),
    }
}

/// (rider discriminant, option name) of the three riders of a card type, in C# order.
fn riders_of(t: CardType) -> [(i32, &'static str); 3] {
    match t {
        CardType::Attack => [(1, "SAPPING"), (2, "VIOLENCE"), (3, "CHOKING")],
        CardType::Skill => [(4, "ENERGIZED"), (5, "WISDOM"), (6, "CHAOS")],
        CardType::Power => [(7, "EXPERTISE"), (8, "CURIOUS"), (9, "IMPROVEMENT")],
        _ => unreachable!(),
    }
}

/// Plays TinkerTime picking option `a` then `b`; returns (type, rider) written to the card.
fn tinker(seed: &str, a: u16, b: u16) -> (CardType, i32) {
    let mut sim = ironclad(seed);
    let deck_before = sim.g.players[0].deck.len();
    sim.debug_enter_event(EventId::TinkerTime);
    assert_eq!(page(&sim), "TINKER_TIME.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["TINKER_TIME.pages.INITIAL.options.CHOOSE_CARD_TYPE"]);
    // Nothing is drawn before the first click.
    let mut rng = event_rng(&sim);
    assert_eq!(rng.counter(), 0);
    sel(&mut sim, 0);
    // `TakeRandom(2, Rng)`: shuffle all three, offer the first two.
    let mut types = [CardType::Attack, CardType::Skill, CardType::Power];
    rng.shuffle(&mut types);
    assert_eq!(page(&sim), "TINKER_TIME.pages.CHOOSE_CARD_TYPE.description");
    assert_eq!(option_keys(&sim), [type_key(types[0]), type_key(types[1])]);
    sel(&mut sim, a);
    let chosen = types[a as usize];
    let mut riders = riders_of(chosen);
    rng.shuffle(&mut riders);
    assert_eq!(page(&sim), "TINKER_TIME.pages.CHOOSE_RIDER.description");
    assert_eq!(
        option_keys(&sim),
        [format!("TINKER_TIME.pages.CHOOSE_RIDER.options.{}", riders[0].1), format!("TINKER_TIME.pages.CHOOSE_RIDER.options.{}", riders[1].1)]
    );
    sel(&mut sim, b);
    assert_eq!(sim.context(), Context::Map);
    // Exactly the two shuffles were drawn from the event's Rng.
    assert_eq!(event_rng(&sim).counter(), rng.counter());
    assert_eq!(sim.g.players[0].deck.len(), deck_before + 1);
    let card = *sim.g.players[0].deck.last().unwrap();
    let inst = sim.g.card(card);
    assert_eq!(inst.id, CardId::MadScience);
    assert_eq!(inst.state[TINKER_TIME_TYPE], chosen as i32);
    assert_eq!(inst.state[TINKER_TIME_RIDER], riders[b as usize].0);
    // The card reports the chosen type through its behaviour.
    assert_eq!(core::registry::card_b(CardId::MadScience).card_type(inst), chosen);
    (chosen, riders[b as usize].0)
}

#[test]
fn tinker_time_builds_mad_science_from_type_and_rider() {
    let mut types = Vec::new();
    let mut riders = Vec::new();
    for i in 0..10 {
        for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let (t, r) = tinker(&format!("TINKER{i}"), a, b);
            if !types.contains(&t) {
                types.push(t);
            }
            if !riders.contains(&r) {
                riders.push(r);
            }
        }
    }
    // Over a handful of seeds every type and every rider turns up.
    assert_eq!(types.len(), 3);
    riders.sort();
    assert_eq!(riders, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

#[test]
fn tinker_time_vars() {
    let mut sim = ironclad("TINKERV");
    sim.debug_enter_event(EventId::TinkerTime);
    for (key, v) in [
        ("Damage", 12),
        ("Block", 8),
        ("SappingWeak", 2),
        ("SappingVulnerable", 2),
        ("ViolenceHits", 3),
        ("ChokingDamage", 6),
        ("EnergizedEnergy", 2),
        ("WisdomCards", 3),
        ("ExpertiseStrength", 2),
        ("ExpertiseDexterity", 2),
        ("CuriousReduction", 1),
        ("energyPrefix", 1),
    ] {
        assert_eq!(event_var(&sim, key), Dec::from_i32(v), "{key}");
    }
}

// ------------------------------------------------------------------ Trial

/// A run at the map whose Trial rolls `case` (0 merchant, 1 noble, 2 nondescript) on `Rng.NextInt(3)`.
fn trial_seed(case: i32) -> Sim {
    for i in 0..200 {
        let seed = format!("TRIAL{i}");
        let g = run::new_run_game(&seed, CharacterId::Ironclad, 0);
        if Rng::new(run::event_seed(&g, PlayerId::P0, EventId::Trial)).next_int(3) == case {
            return ironclad(&seed);
        }
    }
    panic!("no seed for case {case}");
}

fn trial_accept(case: i32, name: &str) -> Sim {
    let mut sim = trial_seed(case);
    set_hp(&mut sim, 50, 80);
    sim.g.players[0].gold = 100;
    sim.debug_enter_event(EventId::Trial);
    assert_eq!(page(&sim), "TRIAL.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["TRIAL.pages.INITIAL.options.ACCEPT", "TRIAL.pages.INITIAL.options.REJECT"]);
    assert_eq!(event_var(&sim, "EntrantNumber"), Dec::from_i32(-1));
    sel(&mut sim, 0);
    assert_eq!(page(&sim), format!("TRIAL.pages.{name}.description"));
    assert_eq!(option_keys(&sim), [format!("TRIAL.pages.{name}.options.GUILTY"), format!("TRIAL.pages.{name}.options.INNOCENT")]);
    assert_eq!(event_rng(&sim).counter(), 1);
    sim
}

#[test]
fn trial_merchant_guilty_regret_and_two_relics() {
    let mut sim = trial_accept(0, "MERCHANT");
    let mut g = sim.g.clone();
    let expected = [relic_bag::pull_next_relic_from_front(&mut g, PlayerId::P0), relic_bag::pull_next_relic_from_front(&mut g, PlayerId::P0)];
    let deck = sim.g.players[0].deck.len();
    sel(&mut sim, 0);
    settle(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), expected);
    assert_eq!(count(&sim, CardId::Regret), 1);
    assert!(sim.g.players[0].deck.len() > deck);
}

#[test]
fn trial_merchant_innocent_shame_and_two_upgrades() {
    let mut sim = trial_accept(0, "MERCHANT");
    let before = upgrades(&sim);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (2, 2));
    let picked = [req.cards[0], req.cards[1]];
    sel(&mut sim, 0);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(count(&sim, CardId::Shame), 1);
    assert_eq!(upgrades(&sim), before + 2);
    assert!(picked.iter().all(|c| sim.g.card(*c).upgrade == 1));
}

#[test]
fn trial_noble_guilty_heals_10() {
    let mut sim = trial_accept(1, "NOBLE");
    let deck = deck_ids(&sim);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(hp_of(&sim), (60, 80));
    assert_eq!(deck_ids(&sim), deck);
    assert_eq!(sim.g.players[0].gold, 100);
}

#[test]
fn trial_noble_innocent_regret_and_300_gold() {
    let mut sim = trial_accept(1, "NOBLE");
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 400);
    assert_eq!(count(&sim, CardId::Regret), 1);
    assert_eq!(hp_of(&sim), (50, 80));
}

#[test]
fn trial_nondescript_guilty_doubt_and_two_card_rewards() {
    let mut sim = trial_accept(2, "NONDESCRIPT");
    let deck = sim.g.players[0].deck.len();
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let packs = items(&sim);
    assert_eq!(packs.len(), 2);
    for p in &packs {
        match p {
            ChoiceItem::CardPack(cards) => {
                assert_eq!(cards.len(), 3);
                // ForNonCombatWithDefaultOdds: no upgrade roll.
                assert!(cards.iter().all(|c| sim.g.card(*c).upgrade == 0));
            }
            other => panic!("unexpected reward {other:?}"),
        }
    }
    let ChoiceItem::CardPack(first) = &packs[0] else { unreachable!() };
    let want = sim.g.card(first[1]).id;
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::CardReward);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    assert_eq!(items(&sim).len(), 1);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(count(&sim, CardId::Doubt), 1);
    assert_eq!(sim.g.players[0].deck.len(), deck + 2);
    assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).id, want);
}

#[test]
fn trial_nondescript_innocent_doubt_and_two_transforms() {
    let mut sim = trial_accept(2, "NONDESCRIPT");
    let deck = sim.g.players[0].deck.clone();
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (2, 2));
    let picked = [req.cards[0], req.cards[1]];
    let rng_before = event_rng(&sim).counter();
    sel(&mut sim, 0);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(count(&sim, CardId::Doubt), 1);
    assert_eq!(sim.g.players[0].deck.len(), deck.len() + 1);
    // Both picked cards left the deck; the rest are untouched.
    assert!(picked.iter().all(|c| !sim.g.players[0].deck.contains(c)));
    assert_eq!(deck.iter().filter(|c| sim.g.players[0].deck.contains(c)).count(), deck.len() - 2);
    // One draw of the event's Rng per transformed card.
    assert_eq!(event_rng(&sim).counter(), rng_before + 2);
}

#[test]
fn trial_reject_then_accept_runs_the_trial() {
    let mut sim = trial_seed(1);
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::Trial);
    sel(&mut sim, 1);
    assert_eq!(page(&sim), "TRIAL.pages.REJECT.description");
    assert_eq!(option_keys(&sim), ["TRIAL.pages.REJECT.options.ACCEPT", "TRIAL.pages.REJECT.options.DOUBLE_DOWN"]);
    // Rejecting draws nothing.
    assert_eq!(event_rng(&sim).counter(), 0);
    sel(&mut sim, 0);
    assert_eq!(page(&sim), "TRIAL.pages.NOBLE.description");
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (60, 80));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn trial_double_down_abandons_the_run() {
    let mut sim = ironclad("TRIALDD");
    sim.debug_enter_event(EventId::Trial);
    sel(&mut sim, 1);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::RunOver { victory: false });
    assert!(sim.legal_actions().is_empty());
}

// ------------------------------------------------------------------ EndlessConveyor

const NUM_OF_GRABS: usize = 0;

fn dish_key(id: &str) -> String {
    format!("ENDLESS_CONVEYOR.pages.ALL.options.{id}")
}

/// The dish currently on offer, from the grab option's key (`None` when the option is locked).
fn dish(sim: &Sim) -> Option<String> {
    let (key, locked) = options(sim).remove(0);
    if locked {
        assert_eq!(key, "ENDLESS_CONVEYOR.pages.ALL.options.LOCKED");
        return None;
    }
    Some(key.rsplit('.').next().unwrap().to_string())
}

#[test]
fn endless_conveyor_is_allowed_with_120_gold() {
    let mut sim = ironclad("CONVA");
    sim.g.players[0].gold = 119;
    assert!(!allowed(&sim, EventId::EndlessConveyor));
    sim.g.players[0].gold = 120;
    assert!(allowed(&sim, EventId::EndlessConveyor));
}

#[test]
fn endless_conveyor_first_dish_follows_the_weights() {
    for i in 0..12 {
        let mut sim = ironclad(&format!("CONVW{i}"));
        sim.g.players[0].gold = 200;
        // Hurt on odd seeds (adds the clam roll); a free potion slot always (adds the condiment).
        let hurt = i % 2 == 1;
        set_hp(&mut sim, if hurt { 40 } else { 80 }, 80);
        sim.debug_enter_event(EventId::EndlessConveyor);
        let mut list: Vec<(&str, f32)> = vec![("CAVIAR", 6.0), ("SPICY_SNAPPY", 3.0), ("JELLY_LIVER", 3.0), ("FRIED_EEL", 3.0), ("SUSPICIOUS_CONDIMENT", 3.0)];
        if hurt {
            list.push(("CLAM_ROLL", 6.0));
        }
        let total: f32 = list.iter().map(|d| d.1).sum();
        assert_eq!(total, if hurt { 24.0 } else { 18.0 });
        let roll = Rng::new(run::event_seed(&sim.g, PlayerId::P0, EventId::EndlessConveyor)).next_float(1.0) * total;
        let mut acc = 0f32;
        let mut expected = "";
        for (id, w) in &list {
            acc += w;
            if roll < acc {
                expected = id;
                break;
            }
        }
        assert_eq!(page(&sim), "ENDLESS_CONVEYOR.pages.INITIAL.description");
        assert_eq!(option_keys(&sim), [dish_key(expected), "ENDLESS_CONVEYOR.pages.INITIAL.options.OBSERVE_CHEF".to_string()]);
        // One roll, one draw.
        assert_eq!(event_rng(&sim).counter(), 1);
        assert_eq!(event_state(&sim)[NUM_OF_GRABS], 1);
        assert_eq!(event_var(&sim, "Gold"), Dec::from_i32(40));
        assert_eq!(event_var(&sim, "GoldenFyshGold"), Dec::from_i32(75));
        assert_eq!(event_var(&sim, "ClamRollHeal"), Dec::from_i32(10));
        assert_eq!(event_var(&sim, "CaviarMaxHp"), Dec::from_i32(4));
    }
}

#[test]
fn endless_conveyor_observe_chef_upgrades_a_random_card() {
    let mut sim = ironclad("CONVO");
    sim.g.players[0].gold = 200;
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::StrikeIronclad, 0)]);
    sim.debug_enter_event(EventId::EndlessConveyor);
    let upgradable: Vec<CardUid> = deck[1..].to_vec();
    let expected = event_rng(&sim).next_item(&upgradable).unwrap();
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    for c in &deck {
        let want = if *c == deck[0] || *c == expected { 1 } else { 0 };
        assert_eq!(sim.g.card(*c).upgrade, want);
    }
    assert_eq!(sim.g.players[0].gold, 200);
    assert_eq!(event_rng(&sim).counter(), 2);
}

#[test]
fn endless_conveyor_observe_chef_with_nothing_to_upgrade_draws_nothing() {
    let mut sim = ironclad("CONVO2");
    sim.g.players[0].gold = 200;
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::DefendIronclad, 1)]);
    sim.debug_enter_event(EventId::EndlessConveyor);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(upgrades(&sim), 2);
    assert_eq!(event_rng(&sim).counter(), 1);
}

#[test]
fn endless_conveyor_grab_is_locked_below_40_gold() {
    let mut sim = ironclad("CONVL");
    sim.g.players[0].gold = 39;
    sim.debug_enter_event(EventId::EndlessConveyor);
    assert_eq!(dish(&sim), None);
    assert_eq!(sim.legal_actions().to_vec(), [Action::Select { idx: 1 }]);
    // 45 gold buys one dish (the first is never the free Golden Fysh), then the belt locks.
    let mut sim = ironclad("CONVL");
    sim.g.players[0].gold = 45;
    set_hp(&mut sim, 80, 80);
    sim.debug_enter_event(EventId::EndlessConveyor);
    let first = dish(&sim).expect("unlocked");
    assert_ne!(first, "GOLDEN_FYSH");
    sel(&mut sim, 0);
    while kind(&sim) != SelectKind::Event {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    assert_eq!(sim.g.players[0].gold, 5);
    assert_eq!(page(&sim), "ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.description");
    assert_eq!(
        options(&sim),
        [
            ("ENDLESS_CONVEYOR.pages.ALL.options.LOCKED".to_string(), true),
            ("ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.options.LEAVE".to_string(), false)
        ]
    );
    assert_eq!(sim.legal_actions().to_vec(), [Action::Select { idx: 1 }]);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
}

/// Grabs `grabs` dishes in a row, checking each dish's effect, then leaves. Returns the dishes eaten.
fn conveyor_playthrough(seed: &str, grabs: usize, hp: i32, fill_potions: bool) -> Vec<String> {
    let mut sim = ironclad(seed);
    sim.g.players[0].gold = 2000;
    set_hp(&mut sim, hp, 80);
    if fill_potions {
        for p in sim.g.players[0].potions.iter_mut() {
            *p = Some(PotionInst { id: PotionId::FirePotion, uid: PotionRef(900), queued: false });
        }
    }
    sim.debug_enter_event(EventId::EndlessConveyor);
    let mut eaten: Vec<String> = Vec::new();
    for n in 0..grabs {
        let d = dish(&sim).expect("affordable");
        // Roll n+1 produced this dish: every fifth roll is the Seapunk Salad.
        assert_eq!(event_state(&sim)[NUM_OF_GRABS], n as i32 + 1);
        assert_eq!(d == "SEAPUNK_SALAD", (n + 1) % 5 == 0, "roll {} gave {d}", n + 1);
        // Never the same dish twice in a row; the Golden Fysh is never the first dish.
        assert_ne!(eaten.last(), Some(&d));
        if n == 0 {
            assert_ne!(d, "GOLDEN_FYSH");
        }
        let gold = sim.g.players[0].gold;
        let (hp0, max0) = hp_of(&sim);
        let deck0 = sim.g.players[0].deck.clone();
        let ups0 = upgrades(&sim);
        let potions0 = potion_ids(&sim);
        let rng0 = event_rng(&sim).counter();
        // Draws of this grab's own action on the event's Rng, before the next roll.
        let mut action_draws = 0;
        sel(&mut sim, 0);
        match d.as_str() {
            "CAVIAR" => assert_eq!(hp_of(&sim), (hp0 + 4, max0 + 4)),
            "CLAM_ROLL" => {
                assert!(hp0 < max0, "the clam roll is only served to the hurt");
                assert_eq!(hp_of(&sim), ((hp0 + 10).min(max0), max0));
            }
            "SPICY_SNAPPY" => {
                assert_eq!(upgrades(&sim), ups0 + 1);
                action_draws = 1;
            }
            "FRIED_EEL" => {
                assert_eq!(sim.g.players[0].deck.len(), deck0.len() + 1);
                let c = *sim.g.players[0].deck.last().unwrap();
                assert_eq!(sim.g.card(c).id.def().pool, Some(CardPoolId::ColorlessCardPool));
                assert_eq!(sim.g.card(c).upgrade, 0);
            }
            "SEAPUNK_SALAD" => {
                assert_eq!(sim.g.players[0].deck.len(), deck0.len() + 1);
                assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).id, CardId::FeedingFrenzy);
            }
            "GOLDEN_FYSH" => {}
            "JELLY_LIVER" => {
                assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
                let (req, _) = sim.pending_choice().unwrap();
                assert_eq!((req.min, req.max), (1, 1));
                let picked = req.cards[0];
                sel(&mut sim, 0);
                assert!(!sim.g.players[0].deck.contains(&picked));
                assert_eq!(sim.g.players[0].deck.len(), deck0.len());
                action_draws = 1;
            }
            "SUSPICIOUS_CONDIMENT" => {
                assert!(!fill_potions, "the condiment needs an open potion slot");
                assert_eq!(kind(&sim), SelectKind::Rewards);
                let it = items(&sim);
                assert_eq!(it.len(), 1);
                let ChoiceItem::Potion(p) = it[0] else { panic!("unexpected reward {:?}", it[0]) };
                sel(&mut sim, 0);
                let mut want = potions0.clone();
                want.push(p);
                let mut got = potion_ids(&sim);
                got.sort();
                want.sort();
                assert_eq!(got, want);
            }
            other => panic!("unknown dish {other}"),
        }
        assert_eq!(kind(&sim), SelectKind::Event, "after {d}");
        // 40 gold per dish, except the Golden Fysh, which is free and pays 75.
        assert_eq!(sim.g.players[0].gold, if d == "GOLDEN_FYSH" { gold + 75 } else { gold - 40 }, "{d}");
        // The next roll draws once unless it is the fifth.
        let roll_draws = if (n + 2) % 5 == 0 { 0 } else { 1 };
        assert_eq!(event_rng(&sim).counter(), rng0 + action_draws + roll_draws, "{d}");
        assert_eq!(page(&sim), "ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.description");
        assert_eq!(options(&sim)[1], ("ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.options.LEAVE".to_string(), false));
        eaten.push(d);
    }
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    eaten
}

#[test]
fn endless_conveyor_playthroughs() {
    let mut seen: Vec<String> = Vec::new();
    for i in 0..6 {
        let eaten = conveyor_playthrough(&format!("BELT{i}"), 16, 30, false);
        assert_eq!(eaten.len(), 16);
        for d in eaten {
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
    }
    seen.sort();
    assert_eq!(seen, ["CAVIAR", "CLAM_ROLL", "FRIED_EEL", "GOLDEN_FYSH", "JELLY_LIVER", "SEAPUNK_SALAD", "SPICY_SNAPPY", "SUSPICIOUS_CONDIMENT"]);
}

#[test]
fn endless_conveyor_full_belt_and_full_hp_remove_two_dishes() {
    for i in 0..4 {
        let eaten = conveyor_playthrough(&format!("BELTF{i}"), 12, 80, true);
        assert!(!eaten.iter().any(|d| d == "SUSPICIOUS_CONDIMENT"));
        // Caviar raises current and maximum HP together, so the player stays at full HP.
        assert!(!eaten.iter().any(|d| d == "CLAM_ROLL"));
    }
}

// ------------------------------------------------------------------ TheArchitect

/// Lines of the character's first-visit dialogue (`DefineDialogues`, `VisitIndex = 0`).
fn architect_lines(c: CharacterId) -> usize {
    match c {
        CharacterId::Ironclad => 2,
        CharacterId::Silent => 1,
        CharacterId::Defect => 3,
        CharacterId::Necrobinder => 2,
        CharacterId::Regent => 3,
        #[allow(unreachable_patterns)]
        _ => 0,
    }
}

#[test]
fn the_architect_dialogue_then_proceed() {
    for c in [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent] {
        let mut sim = at_map("ARCH", c);
        let before = (hp_of(&sim), sim.g.players[0].gold, deck_ids(&sim));
        sim.debug_enter_event(EventId::TheArchitect);
        // `Rng.NextItem` on the single valid dialogue still draws.
        assert_eq!(event_rng(&sim).counter(), 1);
        for line in 0..architect_lines(c) - 1 {
            assert_eq!(option_keys(&sim), [format!("THE_ARCHITECT.dialogue.{line}")], "{c:?}");
            sel(&mut sim, 0);
        }
        assert_eq!(option_keys(&sim), ["PROCEED"], "{c:?}");
        sel(&mut sim, 0);
        assert_eq!(sim.context(), Context::Map);
        // Nothing but talk.
        assert_eq!((hp_of(&sim), sim.g.players[0].gold, deck_ids(&sim)), before);
        assert_eq!(event_rng(&sim).counter(), 1);
    }
}

#[test]
fn the_architect_after_the_last_boss_wins_the_run() {
    let mut sim = ironclad("ARCHWIN");
    // Stand in front of the last act's boss, replaced by an easy fight.
    let last = sim.g.run().acts.len() as i32 - 1;
    sim.g.act_index = last;
    {
        let run = sim.g.run_mut();
        run.acts[last as usize].boss = Some(EncounterId::NibbitsWeak);
        run.acts[last as usize].second_boss = None;
        let m = run.map.as_ref().unwrap();
        let boss = m.p(m.boss);
        assert_eq!(boss.ty, MapPointType::Boss);
        assert!(boss.children.is_empty());
        let parent = m.p(*boss.parents.iter().next().unwrap()).coord;
        run.visited.push(parent);
    }
    let travel = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::Travel { .. })).expect("travel");
    sim.step(travel);
    assert_eq!(sim.g.run().room_type, RoomType::Boss);
    let mut guard = 0;
    while sim.context() == Context::CombatPlay {
        for e in sim.g.combat().enemies.clone() {
            if sim.g.is_alive(e) {
                sim.g.creatures[e.0 as usize].hp = 1;
            }
        }
        let attack = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::PlayCard { target: Some(_), .. }));
        sim.step(attack.unwrap_or(Action::EndTurn));
        guard += 1;
        assert!(guard < 200);
    }
    // The stand-in encounter is an ordinary monster room, so it still pays out; leave its rewards.
    if kind(&sim) == SelectKind::Rewards {
        sim.step(Action::Skip);
    }
    assert_eq!(kind(&sim), SelectKind::Event);
    assert_eq!(sim.g.run().event.as_ref().unwrap().id, EventId::TheArchitect);
    assert_eq!(option_keys(&sim), ["THE_ARCHITECT.dialogue.0"]);
    sel(&mut sim, 0);
    assert_eq!(option_keys(&sim), ["PROCEED"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::RunOver { victory: true });
    assert_eq!(sim.g.run().phase, Phase::Finished { victory: true });
    assert!(sim.legal_actions().is_empty());
}

// ------------------------------------------------------------------ FakeMerchant

const STARTED_FIGHT: usize = 6;

const INVENTORY_RELICS: [RelicId; 9] = [
    RelicId::FakeAnchor,
    RelicId::FakeBloodVial,
    RelicId::FakeHappyFlower,
    RelicId::FakeLeesWaffle,
    RelicId::FakeMango,
    RelicId::FakeOrichalcum,
    RelicId::FakeSneckoEye,
    RelicId::FakeStrikeDummy,
    RelicId::FakeVenerableTeaSet,
];

/// The merchant screen's entries: (relic, cost, affordable); panics on anything else but the potion item.
fn merchant_entries(sim: &Sim) -> Vec<(RelicId, i32, bool)> {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    assert_eq!(req.kind, SelectKind::Shop);
    assert!(req.can_skip);
    assert_eq!(req.option_count as usize, req.items.len());
    req.items
        .iter()
        .filter_map(|i| match i {
            ChoiceItem::ShopEntry { entry: ShopEntryInfo::Relic(r), cost, affordable } => Some((*r, *cost, *affordable)),
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

/// The Foul Potion is thrown from the belt while the merchant's screen is open.
fn throw_action(sim: &Sim) -> Option<Action> {
    sim.clone().legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { .. }))
}

fn can_throw(sim: &Sim) -> bool {
    throw_action(sim).is_some()
}

/// Enters the event with `gold`; returns the sim and the inventory the C# would build.
fn fake_merchant(seed: &str, gold: i32, foul_potion: bool) -> (Sim, Vec<(RelicId, i32)>) {
    let mut sim = ironclad(seed);
    sim.g.players[0].gold = gold;
    if foul_potion {
        assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::FoulPotion));
    }
    // `_inventoryRelics.UnstableShuffle(Rng).Take(6)`, each priced `Round(50f * Shops.NextFloat(0.85f, 1.15f))`.
    let mut list = INVENTORY_RELICS.to_vec();
    Rng::new(run::event_seed(&sim.g, PlayerId::P0, EventId::FakeMerchant)).shuffle(&mut list);
    let mut shops = sim.g.players[0].rngs[PStream::Shops as usize].clone();
    let expected: Vec<(RelicId, i32)> = list
        .into_iter()
        .take(6)
        .map(|r| {
            let roll = shops.next_float_range(0.85, 1.15);
            (r, core::dotnet::round::round_half_even((50f32 * roll) as f64) as i32)
        })
        .collect();
    sim.debug_enter_event(EventId::FakeMerchant);
    assert_eq!(sim.g.players[0].rngs[PStream::Shops as usize].counter(), shops.counter());
    (sim, expected)
}

#[test]
fn fake_merchant_is_allowed() {
    let mut sim = ironclad("FAKEA");
    sim.g.players[0].gold = 500;
    assert_eq!(sim.g.act_index, 0);
    assert!(!allowed(&sim, EventId::FakeMerchant));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::FakeMerchant));
    sim.g.players[0].gold = 100;
    assert!(allowed(&sim, EventId::FakeMerchant));
    sim.g.players[0].gold = 99;
    assert!(!allowed(&sim, EventId::FakeMerchant));
    // A Foul Potion is as good as gold.
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::FoulPotion));
    assert!(allowed(&sim, EventId::FakeMerchant));
    sim.g.act_index = 0;
    assert!(!allowed(&sim, EventId::FakeMerchant));
}

#[test]
fn fake_merchant_inventory_is_six_shuffled_fakes_at_about_50_gold() {
    for i in 0..8 {
        let (sim, expected) = fake_merchant(&format!("FAKEI{i}"), 500, false);
        let got = merchant_entries(&sim);
        assert_eq!(got.len(), 6);
        assert_eq!(got.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(), expected);
        for (r, cost, affordable) in &got {
            assert!(INVENTORY_RELICS.contains(r));
            // 50 * [0.85, 1.15) rounded.
            assert!((42..=58).contains(cost), "{cost}");
            assert!(affordable);
        }
        assert!(!can_throw(&sim));
        assert_eq!(event_state(&sim)[STARTED_FIGHT], 0);
    }
}

#[test]
fn fake_merchant_buying_relics_until_sold_out() {
    let (mut sim, expected) = fake_merchant("FAKEB", 500, false);
    let mut gold = 500;
    for (n, (relic, cost)) in expected.iter().enumerate() {
        assert_eq!(merchant_entries(&sim).len(), 6 - n);
        assert_eq!(merchant_entries(&sim)[0], (*relic, *cost, true));
        let (hp0, max0) = hp_of(&sim);
        sel(&mut sim, 0);
        gold -= cost;
        assert_eq!(sim.g.players[0].gold, gold);
        assert_eq!(sim.g.players[0].relics.last().unwrap().id, *relic);
        // The fakes that act on pickup do so.
        match relic {
            RelicId::FakeMango => assert_eq!(hp_of(&sim), (hp0 + 3, max0 + 3)),
            _ => assert_eq!(hp_of(&sim).1, max0),
        }
    }
    // Sold out (never restocked): only leaving remains.
    assert!(merchant_entries(&sim).is_empty());
    assert_eq!(sim.legal_actions().to_vec(), [Action::Skip]);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), expected.iter().map(|e| e.0).collect::<Vec<_>>());
}

#[test]
fn fake_merchant_cannot_buy_without_gold_and_can_leave() {
    let (mut sim, expected) = fake_merchant("FAKEP", 10, false);
    assert!(merchant_entries(&sim).iter().all(|e| !e.2));
    // `PurchaseStatus.FailureGold` would do nothing: an entry the player cannot afford is not a
    // legal pick.
    assert!(!sim.legal_actions().contains(&Action::Select { idx: 2 }));
    assert_eq!(merchant_entries(&sim).iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(), expected);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].gold, 10);
    assert!(relic_ids(&sim).is_empty());
}

#[test]
fn fake_merchant_is_an_event_room_for_hooks() {
    let mut sim = ironclad("FAKEH");
    sim.g.players[0].gold = 500;
    let maw = add_relic_silently(&mut sim.g, PlayerId::P0, RelicId::MawBank);
    add_relic_silently(&mut sim.g, PlayerId::P0, RelicId::TheCourier);
    add_relic_silently(&mut sim.g, PlayerId::P0, RelicId::MembershipCard);
    let mut shops = sim.g.players[0].rngs[PStream::Shops as usize].clone();
    let first_cost = core::dotnet::round::round_half_even((50f32 * shops.next_float_range(0.85, 1.15)) as f64) as i32;
    sim.debug_enter_event(EventId::FakeMerchant);
    // Maw Bank (12 gold per room) pays on entering the room, before the screen opens.
    assert_eq!(sim.g.players[0].gold, 512);
    let entries = merchant_entries(&sim);
    // Not a MerchantRoom: no `ModifyMerchantPrice` (The Courier, Membership Card) and no restock.
    assert_eq!(entries[0].1, first_cost);
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].gold, 512 - first_cost);
    assert_eq!(merchant_entries(&sim).len(), 5);
    // `Hook.AfterItemPurchased` fired: Maw Bank's `HasItemBeenBought`.
    assert_eq!(sim.g.relic(maw).unwrap().state[0], 1);
}

/// Kills every enemy with Strikes (their HP is forced to 1 first).
fn win_fight(sim: &mut Sim) {
    let mut guard = 0;
    while sim.context() == Context::CombatPlay {
        for e in sim.g.combat().enemies.clone() {
            if sim.g.is_alive(e) {
                sim.g.creatures[e.0 as usize].hp = 1;
                sim.g.creatures[e.0 as usize].block = 0;
            }
        }
        let attack = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::PlayCard { target: Some(_), .. }));
        sim.step(attack.unwrap_or(Action::EndTurn));
        guard += 1;
        assert!(guard < 200);
    }
}

fn foul_potion_fight(buy_first: bool) {
    let (mut sim, expected) = fake_merchant("FAKEF", 500, true);
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0); 5]);
    assert!(can_throw(&sim));
    let mut stocked: Vec<RelicId> = expected.iter().map(|e| e.0).collect();
    let mut gold = 500;
    if buy_first {
        sel(&mut sim, 1);
        gold -= expected[1].1;
        stocked.remove(1);
        assert!(can_throw(&sim));
    }
    let throw = throw_action(&sim).expect("foul potion usable");
    sim.step(throw);
    // The potion is spent and the fight is on.
    assert_eq!(sim.context(), Context::CombatPlay);
    assert!(potion_ids(&sim).is_empty());
    assert_eq!(sim.g.run().phase, Phase::Combat);
    assert_eq!(event_state(&sim)[STARTED_FIGHT], 1);
    let enemies = sim.g.combat().enemies.clone();
    assert_eq!(enemies.len(), 1);
    assert_eq!(sim.g.monster(enemies[0]).id, MonsterId::FakeMerchantMonster);
    assert_eq!(hp(&sim, enemies[0]), 165);
    win_fight(&mut sim);
    // 300 gold, the rug, and whatever was still in stock.
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let mut want = vec![ChoiceItem::Gold(300), ChoiceItem::Relic(RelicId::FakeMerchantsRug)];
    want.extend(stocked.iter().map(|r| ChoiceItem::Relic(*r)));
    let got = items(&sim);
    assert_eq!(got[..want.len()], want[..]);
    // Anything after that is the monster room's own card reward / potion.
    assert!(got[want.len()..].iter().all(|i| matches!(i, ChoiceItem::CardPack(_) | ChoiceItem::Potion(_))));
    for _ in 0..want.len() {
        sel(&mut sim, 0);
    }
    assert_eq!(sim.g.players[0].gold, gold + 300);
    let mut relics = relic_ids(&sim);
    if buy_first {
        assert_eq!(relics.remove(0), expected[1].0);
    }
    assert_eq!(relics[0], RelicId::FakeMerchantsRug);
    assert_eq!(relics[1..], stocked[..]);
    sim.step(Action::Skip);
    // `shouldResumeAfterCombat: false`: straight back to the map.
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn fake_merchant_foul_potion_starts_the_fight_for_rug_and_stock() {
    foul_potion_fight(false);
}

#[test]
fn fake_merchant_foul_potion_after_a_purchase_leaves_out_the_bought_relic() {
    foul_potion_fight(true);
}

#[test]
fn fake_merchant_foul_potion_is_on_offer_without_gold() {
    let (mut sim, _) = fake_merchant("FAKEF2", 0, true);
    assert!(can_throw(&sim));
    // Without gold the throw is still on offer.
    assert_eq!(items(&sim).len(), 6);
    let throw = throw_action(&sim).expect("foul potion usable");
    sim.step(throw);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert!(potion_ids(&sim).is_empty());
    // The potion's own out-of-combat effects did not run: no merchant-room gold, no damage.
    assert_eq!(sim.g.players[0].gold, 0);
    let e = sim.g.combat().enemies[0];
    assert_eq!(hp(&sim, e), 165);
}

// ------------------------------------------------------------------ CrystalSphere

/// An independent model of `CrystalSphereMinigame`, written from the C#.
#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Relic,
    Potion(PotionRarity),
    Card(CardRarity),
    Curse,
    Gold(bool),
}

impl K {
    fn size(self) -> (i32, i32) {
        match self {
            K::Relic => (4, 4),
            K::Potion(PotionRarity::Rare) => (2, 2),
            K::Potion(_) => (1, 3),
            K::Card(_) | K::Curse => (2, 2),
            K::Gold(false) => (1, 1),
            K::Gold(true) => (2, 1),
        }
    }
    fn symbol(self) -> char {
        match self {
            K::Relic => 'R',
            K::Potion(PotionRarity::Rare) => 'O',
            K::Potion(_) => 'o',
            K::Card(CardRarity::Rare) => '3',
            K::Card(CardRarity::Uncommon) => '2',
            K::Card(_) => '1',
            K::Curse => 'X',
            K::Gold(false) => 'g',
            K::Gold(true) => 'G',
        }
    }
}

struct Oracle {
    hidden: [[bool; 11]; 11],
    item: [[Option<usize>; 11]; 11],
    items: Vec<(K, (i32, i32))>,
    revealed: Vec<usize>,
    rng: Rng,
    divinations: i32,
    big: bool,
    /// Counter of the player's `Rewards` stream when the minigame started.
    rewards_counter: i32,
}

impl Oracle {
    fn new(mut rng: Rng, divinations: i32) -> Oracle {
        let mut hidden = [[true; 11]; 11];
        // Two rounds of orthogonal growth from each corner: Manhattan distance <= 2.
        for x in 0..11i32 {
            for y in 0..11i32 {
                let d = [(0, 0), (10, 0), (10, 10), (0, 10)].iter().map(|(cx, cy)| (x - cx).abs() + (y - cy).abs()).min().unwrap();
                if d <= 2 {
                    hidden[x as usize][y as usize] = false;
                }
            }
        }
        let mut item = [[None; 11]; 11];
        let mut items = Vec::new();
        let kinds = [
            K::Relic,
            K::Potion(PotionRarity::Common),
            K::Potion(PotionRarity::Common),
            K::Potion(PotionRarity::Rare),
            K::Card(CardRarity::Common),
            K::Card(CardRarity::Uncommon),
            K::Card(CardRarity::Rare),
            K::Curse,
            K::Gold(false),
            K::Gold(false),
            K::Gold(false),
            K::Gold(false),
            K::Gold(false),
            K::Gold(true),
            K::Gold(true),
        ];
        for k in kinds {
            let (w, h) = k.size();
            let mut spots = Vec::new();
            for x in 0..11i32 {
                for y in 0..11i32 {
                    let fits = (0..w).all(|i| {
                        (0..h).all(|j| {
                            let (a, b) = (x + i, y + j);
                            a < 11 && b < 11 && hidden[a as usize][b as usize] && item[a as usize][b as usize].is_none()
                        })
                    });
                    if fits {
                        spots.push((x, y));
                    }
                }
            }
            let pos = rng.next_item(&spots).expect("the oracle assumes every item fits");
            for i in 0..w {
                for j in 0..h {
                    item[(pos.0 + i) as usize][(pos.1 + j) as usize] = Some(items.len());
                }
            }
            items.push((k, pos));
        }
        Oracle { hidden, item, items, revealed: Vec::new(), rng, divinations, big: true, rewards_counter: 0 }
    }

    fn cells_of(&self, i: usize) -> Vec<(i32, i32)> {
        let (k, pos) = self.items[i];
        let (w, h) = k.size();
        (0..w).flat_map(|a| (0..h).map(move |b| (pos.0 + a, pos.1 + b))).collect()
    }

    fn clear(&mut self, x: i32, y: i32) {
        if !(0..11).contains(&x) || !(0..11).contains(&y) || !self.hidden[x as usize][y as usize] {
            return;
        }
        self.hidden[x as usize][y as usize] = false;
        if let Some(i) = self.item[x as usize][y as usize] {
            if self.cells_of(i).iter().all(|(a, b)| !self.hidden[*a as usize][*b as usize]) {
                self.revealed.push(i);
            }
        }
    }

    fn click(&mut self, x: i32, y: i32) {
        assert!(self.hidden[x as usize][y as usize]);
        self.divinations -= 1;
        if self.big {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1), (0, 0)] {
                self.clear(x + dx, y + dy);
            }
        } else {
            self.clear(x, y);
        }
    }

    fn hidden_count(&self) -> usize {
        self.hidden.iter().flatten().filter(|h| **h).count()
    }

    fn page(&self) -> String {
        let mut rows = Vec::new();
        for y in 0..11 {
            let mut s = String::new();
            for x in 0..11 {
                s.push(if self.hidden[x][y] {
                    '#'
                } else {
                    match self.item[x][y] {
                        Some(i) => self.items[i].0.symbol(),
                        None => '.',
                    }
                });
            }
            rows.push(s);
        }
        format!("CRYSTAL_SPHERE.minigame|{}|{}|{}", self.divinations, if self.big { "BIG" } else { "SMALL" }, rows.join("/"))
    }

    fn find(&self, k: K) -> (usize, (i32, i32)) {
        let i = self.items.iter().position(|(x, _)| *x == k).unwrap();
        (i, self.items[i].1)
    }
}

/// Enters the event and picks `option` (0 uncover the future, 1 payment plan).
fn sphere(seed: &str, option: u16) -> (Sim, Oracle) {
    let mut sim = ironclad(seed);
    sim.g.players[0].gold = 300;
    sim.debug_enter_event(EventId::CrystalSphere);
    let mut rng = Rng::new(run::event_seed(&sim.g, PlayerId::P0, EventId::CrystalSphere));
    // `UncoverFutureCost += Rng.NextInt(1, 50)`
    let cost = 50 + rng.next_int_range(1, 50);
    assert!((51..=99).contains(&cost));
    assert_eq!(event_var(&sim, "UncoverFutureCost"), Dec::from_i32(cost));
    assert_eq!(event_var(&sim, "UncoverFutureProphesizeCount"), Dec::from_i32(3));
    assert_eq!(event_var(&sim, "PaymentPlanCount"), Dec::from_i32(6));
    assert_eq!(page(&sim), "CRYSTAL_SPHERE.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["CRYSTAL_SPHERE.pages.INITIAL.options.UNCOVER_FUTURE", "CRYSTAL_SPHERE.pages.INITIAL.options.PAYMENT_PLAN"]);
    sel(&mut sim, option);
    let mut oracle = if option == 0 {
        assert_eq!(sim.g.players[0].gold, 300 - cost);
        assert_eq!(count(&sim, CardId::Debt), 0);
        Oracle::new(rng, 3)
    } else {
        assert_eq!(sim.g.players[0].gold, 300);
        assert_eq!(count(&sim, CardId::Debt), 1);
        Oracle::new(rng, 6)
    };
    // Item placement drew exactly what the model drew.
    assert_eq!(event_rng(&sim).counter(), oracle.rng.counter());
    oracle.rewards_counter = sim.g.players[0].rngs[PStream::Rewards as usize].counter();
    check_screen(&sim, &oracle);
    (sim, oracle)
}

/// The request's structured board in the model's textual form
/// (`CRYSTAL_SPHERE.minigame|<divinations>|<BIG or SMALL>|<rows joined by />`).
fn board_page(req: &ChoiceRequest) -> String {
    use sts2::core::exec::{BoardCell, BoardItem, BoardTool};
    let b = req.board.as_deref().expect("the minigame request carries its board");
    assert_eq!((b.width, b.height), (11, 11));
    assert_eq!(b.cells.len(), 121);
    let rows: Vec<String> = (0..11)
        .map(|y| {
            (0..11)
                .map(|x| match b.cell(x, y).unwrap() {
                    BoardCell::Hidden => '#',
                    BoardCell::Empty => '.',
                    BoardCell::Item(i) => match i {
                        BoardItem::Relic => 'R',
                        BoardItem::RarePotion => 'O',
                        BoardItem::Potion => 'o',
                        BoardItem::RareCardReward => '3',
                        BoardItem::UncommonCardReward => '2',
                        BoardItem::CommonCardReward => '1',
                        BoardItem::Curse => 'X',
                        BoardItem::BigGold => 'G',
                        BoardItem::Gold => 'g',
                    },
                })
                .collect()
        })
        .collect();
    format!("CRYSTAL_SPHERE.minigame|{}|{}|{}", b.divinations_left, if b.tool == BoardTool::Big { "BIG" } else { "SMALL" }, rows.join("/"))
}

/// The pending minigame decision matches the model: page, tool option, one option per hidden cell.
fn check_screen(sim: &Sim, o: &Oracle) {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    assert_eq!(req.kind, SelectKind::Options);
    assert!(!req.can_skip);
    assert_eq!((req.min, req.max), (1, 1));
    assert_eq!(req.page.as_deref(), Some("CRYSTAL_SPHERE.minigame"));
    assert_eq!(board_page(req), o.page());
    assert_eq!(req.items.len(), o.hidden_count() + 1);
    assert_eq!(req.option_count as usize, req.items.len());
    let tool = if o.big { "CRYSTAL_SPHERE.minigame.TOOL_SMALL" } else { "CRYSTAL_SPHERE.minigame.TOOL_BIG" };
    assert_eq!(req.items[0], ChoiceItem::Text(tool.to_string()));
    let mut n = 1;
    for x in 0..11 {
        for y in 0..11 {
            if o.hidden[x][y] {
                assert_eq!(req.items[n], ChoiceItem::Cell { x: x as u8, y: y as u8 });
                n += 1;
            }
        }
    }
    // Every option is legal.
    assert_eq!(sim.pending_choice().unwrap().0.items.len(), req.items.len());
}

fn toggle_tool(sim: &mut Sim, o: &mut Oracle) {
    sel(sim, 0);
    o.big = !o.big;
    check_screen(sim, o);
}

fn click(sim: &mut Sim, o: &mut Oracle, x: i32, y: i32) {
    let idx = items(sim).iter().position(|i| *i == ChoiceItem::Cell { x: x as u8, y: y as u8 }).unwrap_or_else(|| panic!("cell {x},{y} is not clickable")) as u16;
    let doubt = count(sim, CardId::Doubt);
    let curse_before = o.revealed.iter().any(|i| o.items[*i].0 == K::Curse);
    sel(sim, idx);
    o.click(x, y);
    let curse_after = o.revealed.iter().any(|i| o.items[*i].0 == K::Curse);
    // The curse strikes the moment it is uncovered.
    assert_eq!(count(sim, CardId::Doubt), doubt + (curse_after && !curse_before) as usize);
    if o.divinations > 0 {
        check_screen(sim, o);
    }
}

fn reward_index(i: &ChoiceItem) -> i32 {
    match i {
        ChoiceItem::Gold(_) => 1,
        ChoiceItem::Potion(_) => 2,
        ChoiceItem::Relic(_) => 3,
        ChoiceItem::CardPack(_) => 5,
        other => panic!("unexpected reward {other:?}"),
    }
}

/// After the last divination: the uncovered items come up as rewards, in reveal order within each
/// reward type. Takes them all and returns to the map.
fn finish_sphere(sim: &mut Sim, o: &mut Oracle) {
    assert_eq!(o.divinations, 0);
    // `ToReward` in reveal order: only potions draw (their `NextItem`), before anything is populated.
    #[derive(Debug)]
    enum Want {
        Gold(i32),
        Potion(PotionId),
        Relic,
        Cards(CardRarity),
    }
    let mut want: Vec<(i32, Want)> = Vec::new();
    for &i in &o.revealed {
        match o.items[i].0 {
            K::Relic => want.push((3, Want::Relic)),
            K::Potion(r) => {
                let options: Vec<PotionId> = relic_bag::potion_options(&sim.g, PlayerId::P0, &[]).into_iter().filter(|p| p.def().rarity == r).collect();
                want.push((2, Want::Potion(o.rng.next_item(&options).unwrap())));
            }
            K::Card(r) => want.push((5, Want::Cards(r))),
            K::Curse => {}
            K::Gold(big) => want.push((1, Want::Gold(if big { 30 } else { 10 }))),
        }
    }
    want.sort_by_key(|w| w.0);
    if want.is_empty() {
        assert_eq!(sim.context(), Context::Map);
        return;
    }
    assert_eq!(kind(sim), SelectKind::Rewards);
    let got = items(sim);
    assert_eq!(got.len(), want.len(), "{got:?} vs {want:?}");
    let pool = sim.g.players[0].character.def().card_pool.unwrap();
    for (g, (idx, w)) in got.iter().zip(&want) {
        assert_eq!(reward_index(g), *idx);
        match (g, w) {
            (ChoiceItem::Gold(a), Want::Gold(b)) => assert_eq!(a, b),
            (ChoiceItem::Potion(a), Want::Potion(b)) => assert_eq!(a, b),
            (ChoiceItem::Relic(_), Want::Relic) => {}
            (ChoiceItem::CardPack(cards), Want::Cards(r)) => {
                assert_eq!(cards.len(), 3);
                for c in cards {
                    assert_eq!(sim.g.card(*c).id.def().rarity, *r);
                    assert_eq!(sim.g.card(*c).id.def().pool, Some(pool));
                }
            }
            other => panic!("mismatch {other:?}"),
        }
    }
    // Every reward was rolled with the event's own Rng (`SetRng` / `WithRngOverride`), not the player's.
    assert_eq!(sim.g.players[0].rngs[PStream::Rewards as usize].counter(), o.rewards_counter);
    // Populating: one draw per gold pile (`NextInt(amount, amount + 1)`), one rarity roll per relic,
    // a card pick and an upgrade roll for each of a pack's three cards; a given potion draws nothing more.
    let populate: i32 = want
        .iter()
        .map(|w| match w.1 {
            Want::Gold(_) | Want::Relic => 1,
            Want::Potion(_) => 0,
            Want::Cards(_) => 6,
        })
        .sum();
    assert_eq!(event_rng(sim).counter(), o.rng.counter() + populate);
    // Gold first (it sorts first), and it is exactly the item's amount.
    let gold: i32 = want.iter().map(|w| if let Want::Gold(a) = w.1 { a } else { 0 }).sum();
    let before = sim.g.players[0].gold;
    for _ in want.iter().filter(|w| matches!(w.1, Want::Gold(_))) {
        sel(sim, 0);
    }
    assert_eq!(sim.g.players[0].gold, before + gold);
    let mut guard = 0;
    while matches!(sim.context(), Context::Choice(_)) {
        let n = items(sim).len();
        if kind(sim) == SelectKind::Rewards && n > 0 {
            sel(sim, 0);
            if kind_opt(sim) == Some(SelectKind::Rewards) && items(sim).len() == n {
                sim.step(Action::Skip);
            }
        } else {
            let a = sim.legal_actions()[0];
            sim.step(a);
        }
        guard += 1;
        assert!(guard < 200);
    }
    assert_eq!(sim.context(), Context::Map);
}

fn kind_opt(sim: &Sim) -> Option<SelectKind> {
    match sim.context() {
        Context::Choice(k) => Some(k),
        _ => None,
    }
}

#[test]
fn crystal_sphere_is_allowed() {
    let mut sim = ironclad("ORBA");
    sim.g.players[0].gold = 100;
    assert!(!allowed(&sim, EventId::CrystalSphere));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::CrystalSphere));
    sim.g.players[0].gold = 99;
    assert!(!allowed(&sim, EventId::CrystalSphere));
}

#[test]
fn crystal_sphere_board_layout() {
    for i in 0..10 {
        let (_, o) = sphere(&format!("ORBL{i}"), 0);
        // 24 corner cells start uncovered and hold nothing.
        assert_eq!(o.hidden_count(), 121 - 24);
        for x in 0..11 {
            for y in 0..11 {
                if !o.hidden[x][y] {
                    assert!(o.item[x][y].is_none());
                }
            }
        }
        // 15 items covering 16 + 3 + 3 + 4 + 12 + 4 + 5 + 4 cells, none overlapping.
        assert_eq!(o.items.len(), 15);
        assert_eq!(o.item.iter().flatten().filter(|c| c.is_some()).count(), 51);
        assert!(o.page().ends_with("|3|BIG|...#####.../..#######../.#########./###########/###########/###########/###########/###########/.#########./..#######../...#####..."));
    }
}

#[test]
fn crystal_sphere_uncover_future_three_big_divinations() {
    for i in 0..12 {
        let (mut sim, mut o) = sphere(&format!("ORBU{i}"), 0);
        // Always the first hidden cell: three clicks, each clearing its 3x3 neighbourhood.
        for n in 0..3 {
            assert_eq!(o.divinations, 3 - n);
            let (x, y) = (0..11).flat_map(|x| (0..11).map(move |y| (x, y))).find(|(x, y)| o.hidden[*x as usize][*y as usize]).unwrap();
            click(&mut sim, &mut o, x, y);
        }
        finish_sphere(&mut sim, &mut o);
    }
}

#[test]
fn crystal_sphere_random_playthroughs_with_tool_switches() {
    let mut revealed_any = 0;
    for i in 0..30 {
        let option = (i % 2) as u16;
        let (mut sim, mut o) = sphere(&format!("ORBR{i}"), option);
        let mut picker = Rng::new(1000 + i);
        let mut clicks = 0;
        let mut steps = 0;
        while o.divinations > 0 {
            steps += 1;
            assert!(steps < 100);
            if picker.next_int(4) == 0 {
                toggle_tool(&mut sim, &mut o);
                continue;
            }
            let cells: Vec<(i32, i32)> = (0..11).flat_map(|x| (0..11).map(move |y| (x, y))).filter(|(x, y)| o.hidden[*x as usize][*y as usize]).collect();
            let (x, y) = picker.next_item(&cells).unwrap();
            let before = o.hidden_count();
            let big = o.big;
            click(&mut sim, &mut o, x, y);
            clicks += 1;
            let cleared = before - o.hidden_count();
            assert!(if big { (1..=9).contains(&cleared) } else { cleared == 1 });
        }
        // Exactly as many clicks as divinations; switching tools is free.
        assert_eq!(clicks, if option == 0 { 3 } else { 6 });
        revealed_any += !o.revealed.is_empty() as i32;
        finish_sphere(&mut sim, &mut o);
    }
    assert!(revealed_any > 10, "random play uncovers something in a good share of games");
}

#[test]
fn crystal_sphere_small_tool_uncovers_single_gold_and_big_gold() {
    let (mut sim, mut o) = sphere("ORBG", 0);
    toggle_tool(&mut sim, &mut o);
    // A 1x1 gold: one small divination.
    let (i, (x, y)) = o.find(K::Gold(false));
    click(&mut sim, &mut o, x, y);
    assert_eq!(o.revealed, [i]);
    // A 2x1 big gold: two small divinations, and only the second one reveals it.
    let (j, (x, y)) = o.find(K::Gold(true));
    click(&mut sim, &mut o, x, y);
    assert_eq!(o.revealed, [i]);
    click(&mut sim, &mut o, x + 1, y);
    assert_eq!(o.revealed, [i, j]);
    let gold = sim.g.players[0].gold;
    assert_eq!(kind(&sim), SelectKind::Rewards);
    assert_eq!(items(&sim), [ChoiceItem::Gold(10), ChoiceItem::Gold(30)]);
    finish_sphere(&mut sim, &mut o);
    assert_eq!(sim.g.players[0].gold, gold + 40);
}

#[test]
fn crystal_sphere_payment_plan_relic_and_curse() {
    let mut done = 0;
    for i in 0..40 {
        let (mut sim, mut o) = sphere(&format!("ORBP{i}"), 1);
        let (relic, (rx, ry)) = o.find(K::Relic);
        let (curse, (cx, cy)) = o.find(K::Curse);
        // Four big divinations cover the 4x4 relic, a fifth the 2x2 curse - when each centre is still
        // fogged at its turn (always true for the relic's own cells).
        let centres = [(rx + 1, ry + 1), (rx + 3, ry + 1), (rx + 1, ry + 3), (rx + 3, ry + 3)];
        for (n, (x, y)) in centres.iter().enumerate() {
            assert!(!o.revealed.contains(&relic));
            click(&mut sim, &mut o, *x, *y);
            assert_eq!(o.revealed.contains(&relic), n == 3);
        }
        if !o.hidden[cx as usize][cy as usize] {
            continue;
        }
        let had = o.revealed.contains(&curse);
        click(&mut sim, &mut o, cx, cy);
        assert!(o.revealed.contains(&curse));
        // Debt from the payment plan, Doubt from the uncovered curse.
        assert_eq!(count(&sim, CardId::Debt), 1);
        assert_eq!(count(&sim, CardId::Doubt), 1);
        let _ = had;
        // The sixth divination anywhere.
        let (x, y) = (0..11).flat_map(|x| (0..11).map(move |y| (x, y))).find(|(x, y)| o.hidden[*x as usize][*y as usize]).unwrap();
        click(&mut sim, &mut o, x, y);
        assert_eq!(kind(&sim), SelectKind::Rewards);
        assert!(items(&sim).iter().any(|i| matches!(i, ChoiceItem::Relic(_))));
        let relics = sim.g.players[0].relics.len();
        finish_sphere(&mut sim, &mut o);
        assert_eq!(sim.g.players[0].relics.len(), relics + 1);
        done += 1;
    }
    assert!(done >= 10, "{done}");
}

#[test]
fn crystal_sphere_is_deterministic() {
    let play = |seed: &str| {
        let (mut sim, mut o) = sphere(seed, 1);
        let mut picker = Rng::new(7);
        while o.divinations > 0 {
            let cells: Vec<(i32, i32)> = (0..11).flat_map(|x| (0..11).map(move |y| (x, y))).filter(|(x, y)| o.hidden[*x as usize][*y as usize]).collect();
            let (x, y) = picker.next_item(&cells).unwrap();
            click(&mut sim, &mut o, x, y);
        }
        (sim.state_hash(), o.page())
    };
    assert_eq!(play("ORBD1"), play("ORBD1"));
    assert_ne!(play("ORBD1").1, play("ORBD2").1);
}

#[test]
fn crystal_sphere_failed_population_keeps_items_and_subscribes_them_again() {
    use sts2_content_events::crystal_sphere::minigame::{ItemKind, Minigame, Tool};
    let mut sim = ironclad("ORBX");
    sim.g.players[0].gold = 300;
    sim.debug_enter_event(EventId::CrystalSphere);
    // A board with fog only over a 4x4 block: the relic fits (one candidate), nothing else does.
    let mut hidden = [[false; 11]; 11];
    for row in hidden.iter_mut().take(4) {
        for cell in row.iter_mut().take(4) {
            *cell = true;
        }
    }
    let mut game = Minigame { hidden, cell_item: [[None; 11]; 11], items: Vec::new(), revealed: Vec::new(), divination_count: 16, placed_all_items: false, tool: Tool::Small };
    let draws = event_rng(&sim).counter();
    let (first, second) = sim.with_cx(|cx| {
        let first = game.populate_items(cx);
        let second = game.populate_items(cx);
        Ok((first, second))
    });
    // `flag && PlaceItem`: after the first failure nothing more is placed (or drawn), but every item
    // is still added to `_items`; the retry adds 15 more and subscribes all of them again.
    assert!(!first && !second);
    assert_eq!(event_rng(&sim).counter(), draws + 1);
    assert_eq!(game.items.len(), 30);
    assert_eq!(game.items[0].kind, ItemKind::Relic);
    assert_eq!(game.items[0].position, (0, 0));
    assert!(game.items[..15].iter().all(|i| i.subscriptions == 2));
    assert!(game.items[15..].iter().all(|i| i.subscriptions == 1));
    assert_eq!(game.cell_item.iter().flatten().filter(|c| **c == Some(0)).count(), 16);
    // Uncovering the relic then reports it once per subscription: two rewards.
    sim.with_cx(|cx| {
        for x in 0..4 {
            for y in 0..4 {
                assert!(game.revealed.is_empty());
                game.cell_clicked(cx, x, y)?;
            }
        }
        Ok(())
    });
    assert_eq!(game.revealed, [0, 0]);
    assert!(game.is_finished());
}
