//! Package `events-ancient`, the bespoke events: `TheArchitect`, `TinkerTime`, `Trial`,
//! `EndlessConveyor`, `FakeMerchant`, `CrystalSphere`.

mod common;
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

fn count(sim: &Sim, id: CardId) -> usize {
    deck_ids(sim).iter().filter(|c| **c == id).count()
}

fn upgrades(sim: &Sim) -> i32 {
    sim.g.player.deck.iter().map(|c| sim.g.card(*c).upgrade as i32).sum()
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

fn potion_ids(sim: &Sim) -> Vec<PotionId> {
    sim.g.player.potions.iter().flatten().map(|p| p.id).collect()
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
    let deck_before = sim.g.player.deck.len();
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
    assert_eq!(sim.g.player.deck.len(), deck_before + 1);
    let card = *sim.g.player.deck.last().unwrap();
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
        if Rng::new(run::event_seed(&g, EventId::Trial)).next_int(3) == case {
            return ironclad(&seed);
        }
    }
    panic!("no seed for case {case}");
}

fn trial_accept(case: i32, name: &str) -> Sim {
    let mut sim = trial_seed(case);
    set_hp(&mut sim, 50, 80);
    sim.g.player.gold = 100;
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
    let expected = [relic_bag::pull_next_relic_from_front(&mut g), relic_bag::pull_next_relic_from_front(&mut g)];
    let deck = sim.g.player.deck.len();
    sel(&mut sim, 0);
    settle(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(relic_ids(&sim), expected);
    assert_eq!(count(&sim, CardId::Regret), 1);
    assert!(sim.g.player.deck.len() > deck);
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
    assert_eq!(sim.g.player.gold, 100);
}

#[test]
fn trial_noble_innocent_regret_and_300_gold() {
    let mut sim = trial_accept(1, "NOBLE");
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.player.gold, 400);
    assert_eq!(count(&sim, CardId::Regret), 1);
    assert_eq!(hp_of(&sim), (50, 80));
}

#[test]
fn trial_nondescript_guilty_doubt_and_two_card_rewards() {
    let mut sim = trial_accept(2, "NONDESCRIPT");
    let deck = sim.g.player.deck.len();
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
    assert_eq!(sim.g.player.deck.len(), deck + 2);
    assert_eq!(sim.g.card(*sim.g.player.deck.last().unwrap()).id, want);
}

#[test]
fn trial_nondescript_innocent_doubt_and_two_transforms() {
    let mut sim = trial_accept(2, "NONDESCRIPT");
    let deck = sim.g.player.deck.clone();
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
    assert_eq!(sim.g.player.deck.len(), deck.len() + 1);
    // Both picked cards left the deck; the rest are untouched.
    assert!(picked.iter().all(|c| !sim.g.player.deck.contains(c)));
    assert_eq!(deck.iter().filter(|c| sim.g.player.deck.contains(c)).count(), deck.len() - 2);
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
    sim.g.player.gold = 119;
    assert!(!allowed(&sim, EventId::EndlessConveyor));
    sim.g.player.gold = 120;
    assert!(allowed(&sim, EventId::EndlessConveyor));
}

#[test]
fn endless_conveyor_first_dish_follows_the_weights() {
    for i in 0..12 {
        let mut sim = ironclad(&format!("CONVW{i}"));
        sim.g.player.gold = 200;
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
        let roll = Rng::new(run::event_seed(&sim.g, EventId::EndlessConveyor)).next_float(1.0) * total;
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
    sim.g.player.gold = 200;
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
    assert_eq!(sim.g.player.gold, 200);
    assert_eq!(event_rng(&sim).counter(), 2);
}

#[test]
fn endless_conveyor_observe_chef_with_nothing_to_upgrade_draws_nothing() {
    let mut sim = ironclad("CONVO2");
    sim.g.player.gold = 200;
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
    sim.g.player.gold = 39;
    sim.debug_enter_event(EventId::EndlessConveyor);
    assert_eq!(dish(&sim), None);
    assert_eq!(sim.legal_actions().to_vec(), [Action::Select { idx: 1 }]);
    // 45 gold buys one dish (the first is never the free Golden Fysh), then the belt locks.
    let mut sim = ironclad("CONVL");
    sim.g.player.gold = 45;
    set_hp(&mut sim, 80, 80);
    sim.debug_enter_event(EventId::EndlessConveyor);
    let first = dish(&sim).expect("unlocked");
    assert_ne!(first, "GOLDEN_FYSH");
    sel(&mut sim, 0);
    while kind(&sim) != SelectKind::Event {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    assert_eq!(sim.g.player.gold, 5);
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
    sim.g.player.gold = 2000;
    set_hp(&mut sim, hp, 80);
    if fill_potions {
        for p in sim.g.player.potions.iter_mut() {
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
        let gold = sim.g.player.gold;
        let (hp0, max0) = hp_of(&sim);
        let deck0 = sim.g.player.deck.clone();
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
                assert_eq!(sim.g.player.deck.len(), deck0.len() + 1);
                let c = *sim.g.player.deck.last().unwrap();
                assert_eq!(sim.g.card(c).id.def().pool, Some(CardPoolId::ColorlessCardPool));
                assert_eq!(sim.g.card(c).upgrade, 0);
            }
            "SEAPUNK_SALAD" => {
                assert_eq!(sim.g.player.deck.len(), deck0.len() + 1);
                assert_eq!(sim.g.card(*sim.g.player.deck.last().unwrap()).id, CardId::FeedingFrenzy);
            }
            "GOLDEN_FYSH" => {}
            "JELLY_LIVER" => {
                assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
                let (req, _) = sim.pending_choice().unwrap();
                assert_eq!((req.min, req.max), (1, 1));
                let picked = req.cards[0];
                sel(&mut sim, 0);
                assert!(!sim.g.player.deck.contains(&picked));
                assert_eq!(sim.g.player.deck.len(), deck0.len());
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
        assert_eq!(sim.g.player.gold, if d == "GOLDEN_FYSH" { gold + 75 } else { gold - 40 }, "{d}");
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
        let before = (hp_of(&sim), sim.g.player.gold, deck_ids(&sim));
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
        assert_eq!((hp_of(&sim), sim.g.player.gold, deck_ids(&sim)), before);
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
