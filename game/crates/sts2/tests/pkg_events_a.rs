//! Package `events-a`: the regular events named A-L.

mod common;
use common::*;
use sts2::core::dotnet::{Dec, Rng};
use sts2::core::exec::ChoiceItem;
use sts2::core::registry::event_b;
use sts2::core::run::{self, event, relic_bag};
use sts2::*;

// ------------------------------------------------------------------ helpers

/// A run advanced to the map, with relics removed so that only the event under test acts.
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

fn set_hp(sim: &mut Sim, hp: i32, max_hp: i32) {
    sim.g.creatures[0].hp = hp;
    sim.g.creatures[0].max_hp = max_hp;
}

fn hp_of(sim: &Sim) -> (i32, i32) {
    (sim.g.creatures[0].hp, sim.g.creatures[0].max_hp)
}

fn has_relic(sim: &Sim, id: RelicId) -> bool {
    sim.g.players[0].relics.iter().any(|r| r.id == id)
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

fn allowed(sim: &Sim, id: EventId) -> bool {
    event_b(id).is_allowed(&sim.g)
}

/// The event's own Rng as it is when the event starts.
fn event_rng(sim: &Sim, id: EventId) -> Rng {
    Rng::new(run::event_seed(&sim.g, PlayerId::P0, id))
}

/// `StableShuffle` of deck cards: sort by (model id, upgrade), then shuffle.
fn stable_shuffled(sim: &Sim, mut cards: Vec<CardUid>, rng: &mut Rng) -> Vec<CardUid> {
    cards.sort_by_key(|c| (sim.g.card(*c).id.sort_rank(), sim.g.card(*c).upgrade));
    rng.shuffle(&mut cards);
    cards
}


// ------------------------------------------------------------------ AbyssalBaths

#[test]
fn abyssal_baths_abstain_heals_10() {
    let mut sim = ironclad("BATHS1");
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::AbyssalBaths);
    assert_eq!(page(&sim), "ABYSSAL_BATHS.pages.INITIAL.description");
    assert_eq!(option_keys(&sim), ["ABYSSAL_BATHS.pages.INITIAL.options.IMMERSE", "ABYSSAL_BATHS.pages.INITIAL.options.ABSTAIN"]);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (60, 80));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn abyssal_baths_immerse_and_linger_scale_damage() {
    let mut sim = ironclad("BATHS2");
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::AbyssalBaths);
    sel(&mut sim, 0);
    // +2 max HP (and HP), then 3 damage.
    assert_eq!(hp_of(&sim), (49, 82));
    assert_eq!(page(&sim), "ABYSSAL_BATHS.pages.IMMERSE.description");
    assert_eq!(option_keys(&sim), ["ABYSSAL_BATHS.pages.ALL.options.LINGER", "ABYSSAL_BATHS.pages.ALL.options.EXIT_BATHS"]);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (47, 84));
    assert_eq!(page(&sim), "ABYSSAL_BATHS.pages.LINGER1.description");
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (44, 86));
    assert_eq!(page(&sim), "ABYSSAL_BATHS.pages.LINGER2.description");
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (44, 86));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn abyssal_baths_linger_count_caps_at_9() {
    let mut sim = ironclad("BATHS3");
    set_hp(&mut sim, 999, 999);
    sim.debug_enter_event(EventId::AbyssalBaths);
    sel(&mut sim, 0);
    for i in 1..=10 {
        sel(&mut sim, 0);
        assert_eq!(page(&sim), format!("ABYSSAL_BATHS.pages.LINGER{}.description", i.min(9)));
    }
    // 11 immersions: +22 max HP, 3+4+..+13 = 88 damage.
    assert_eq!(hp_of(&sim), (999 + 22 - 88, 1021));
}

#[test]
fn abyssal_baths_warns_then_kills() {
    let mut sim = ironclad("BATHS4");
    set_hp(&mut sim, 10, 80);
    sim.debug_enter_event(EventId::AbyssalBaths);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (9, 82));
    sel(&mut sim, 0);
    // Next linger would cost 5 - 2 = 3 net: 7 HP is safe.
    assert_eq!(hp_of(&sim), (7, 84));
    assert_eq!(page(&sim), "ABYSSAL_BATHS.pages.LINGER1.description");
    sel(&mut sim, 0);
    // Next would cost 6 - 2 = 4 net with 4 HP left.
    assert_eq!(hp_of(&sim), (4, 86));
    assert_eq!(page(&sim), "ABYSSAL_BATHS.pages.DEATH_WARNING.description");
    sel(&mut sim, 0);
    assert_eq!(sim.g.creatures[0].hp, 0);
    assert!(sim.g.lost);
    assert!(sim.pending_choice().is_none());
}

// ------------------------------------------------------------------ Amalgamator

#[test]
fn amalgamator_is_allowed_needs_two_basic_strikes_and_defends() {
    let mut sim = ironclad("AMAL0");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::StrikeIronclad, 1), (CardId::DefendIronclad, 0), (CardId::DefendIronclad, 0)]);
    assert!(allowed(&sim, EventId::Amalgamator));
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)]);
    assert!(!allowed(&sim, EventId::Amalgamator));
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)]);
    assert!(!allowed(&sim, EventId::Amalgamator));
    // Non-basic Strike-tagged cards do not count.
    assert!(CardId::PerfectedStrike.def().tags.contains(Tags::STRIKE));
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::PerfectedStrike, 0), (CardId::DefendIronclad, 0), (CardId::DefendIronclad, 0)]);
    assert!(!allowed(&sim, EventId::Amalgamator));
}

#[test]
fn amalgamator_combine_strikes() {
    let mut sim = ironclad("AMAL1");
    set_deck(
        &mut sim,
        &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::StrikeIronclad, 1), (CardId::Bash, 0), (CardId::StrikeIronclad, 0), (CardId::PerfectedStrike, 0), (CardId::DefendIronclad, 0)],
    );
    sim.debug_enter_event(EventId::Amalgamator);
    assert_eq!(option_keys(&sim), ["AMALGAMATOR.pages.INITIAL.options.COMBINE_STRIKES", "AMALGAMATOR.pages.INITIAL.options.COMBINE_DEFENDS"]);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    // Only the basic Strikes are offered.
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad; 3]);
    sel(&mut sim, 0);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(
        deck_ids(&sim),
        [CardId::DefendIronclad, CardId::Bash, CardId::StrikeIronclad, CardId::PerfectedStrike, CardId::DefendIronclad, CardId::UltimateStrike]
    );
}

#[test]
fn amalgamator_combine_defends_with_exactly_two_needs_no_choice() {
    let mut sim = ironclad("AMAL2");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::Amalgamator);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::StrikeIronclad, CardId::Bash, CardId::UltimateDefend]);
}

// ------------------------------------------------------------------ AromaOfChaos

#[test]
fn aroma_of_chaos_let_go_transforms_with_the_event_rng() {
    let mut sim = ironclad("AROMA1");
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    let pool = core::factory::default_transformation_options(&sim.g, deck[1], false);
    assert!(!pool.contains(&CardId::Bash));
    let expected = event_rng(&sim, EventId::AromaOfChaos).next_item(&pool).unwrap();
    sim.debug_enter_event(EventId::AromaOfChaos);
    assert_eq!(option_keys(&sim), ["AROMA_OF_CHAOS.pages.INITIAL.options.LET_GO", "AROMA_OF_CHAOS.pages.INITIAL.options.MAINTAIN_CONTROL"]);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::Bash, CardId::DefendIronclad]);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::DefendIronclad, expected]);
    assert!(matches!(expected.def().rarity, CardRarity::Common | CardRarity::Uncommon | CardRarity::Rare));
    assert_eq!(expected.def().pool, Some(CardPoolId::IroncladCardPool));
}

#[test]
fn aroma_of_chaos_maintain_control_upgrades_one_card() {
    let mut sim = ironclad("AROMA2");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::Bash, 0), (CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::AromaOfChaos);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    // The already upgraded Strike is not offered.
    assert_eq!(choice_cards(&sim), [CardId::Bash, CardId::DefendIronclad]);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    let ups: Vec<u8> = sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
    assert_eq!(ups, [1, 0, 1]);
}

// ------------------------------------------------------------------ BattlewornDummy

const DUMMY_DECK: [(CardId, u8); 5] =
    [(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Anger, 0), (CardId::ShrugItOff, 0)];

/// Enters the event with [`DUMMY_DECK`] and starts the fight for `setting` (0-based option).
fn dummy_fight(seed: &str, setting: u16) -> Sim {
    let mut sim = ironclad(seed);
    set_deck(&mut sim, &DUMMY_DECK);
    sim.debug_enter_event(EventId::BattlewornDummy);
    assert_eq!(page(&sim), "BATTLEWORN_DUMMY.pages.INITIAL.description");
    assert_eq!(
        option_keys(&sim),
        ["BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_1", "BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_2", "BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_3"]
    );
    assert_eq!(event::var_int(&sim.g, "Setting1Hp"), 75);
    assert_eq!(event::var_int(&sim.g, "Setting2Hp"), 150);
    assert_eq!(event::var_int(&sim.g, "Setting3Hp"), 300);
    sel(&mut sim, setting);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(sim.g.combat().encounter, Some(EncounterId::BattlewornDummyEventEncounter));
    sim
}

/// Kills the dummy with a Strike.
fn kill_dummy(sim: &mut Sim) {
    let e = enemy(sim, 0);
    sim.g.creatures[e.0 as usize].hp = 1;
    play(sim, CardId::StrikeIronclad, Some(e));
}

#[test]
fn battleworn_dummy_setting_1_rewards_a_potion() {
    let mut sim = dummy_fight("DUMMY1", 0);
    let e = enemy(&sim, 0);
    assert_eq!(sim.g.monster(e).id, MonsterId::BattleFriendV1);
    assert_eq!(hp(&sim, e), 75);
    let expected = sim.g.players[0].rngs[PStream::Rewards as usize].clone().next_item(&relic_bag::potion_options(&sim.g, PlayerId::P0, &[])).unwrap();
    kill_dummy(&mut sim);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items, [ChoiceItem::Potion(expected)]);
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].potions.iter().flatten().map(|p| p.id).collect::<Vec<_>>(), [expected]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn battleworn_dummy_setting_2_upgrades_two_random_cards() {
    let mut sim = dummy_fight("DUMMY2", 1);
    let e = enemy(&sim, 0);
    assert_eq!(sim.g.monster(e).id, MonsterId::BattleFriendV2);
    assert_eq!(hp(&sim, e), 150);
    let mut rng = event_rng(&sim, EventId::BattlewornDummy);
    let expected: Vec<CardUid> = stable_shuffled(&sim, sim.g.players[0].deck.clone(), &mut rng).into_iter().take(2).collect();
    kill_dummy(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    let upgraded: Vec<CardUid> = sim.g.players[0].deck.iter().copied().filter(|c| sim.g.card(*c).upgrade == 1).collect();
    assert_eq!(upgraded.len(), 2);
    for c in expected {
        assert!(upgraded.contains(&c));
    }
}

#[test]
fn battleworn_dummy_setting_3_grants_the_next_relic() {
    let mut sim = dummy_fight("DUMMY3", 2);
    let e = enemy(&sim, 0);
    assert_eq!(sim.g.monster(e).id, MonsterId::BattleFriendV3);
    assert_eq!(hp(&sim, e), 300);
    let expected = relic_bag::pull_next_relic_from_front(&mut sim.g.clone(), PlayerId::P0);
    kill_dummy(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(), [expected]);
}

#[test]
fn battleworn_dummy_running_out_of_time_gives_nothing() {
    for setting in 0..3 {
        let mut sim = dummy_fight("DUMMY4", setting);
        for _ in 0..3 {
            assert_eq!(sim.context(), Context::CombatPlay);
            sim.step(Action::EndTurn);
        }
        assert_eq!(sim.context(), Context::Map);
        assert!(sim.g.players[0].relics.is_empty());
        assert!(sim.g.players[0].potions.iter().all(|p| p.is_none()));
        assert!(sim.g.players[0].deck.iter().all(|c| sim.g.card(*c).upgrade == 0));
        assert_eq!(sim.g.players[0].deck.len(), 5);
    }
}

// ------------------------------------------------------------------ BrainLeech

#[test]
fn brain_leech_is_allowed_in_the_first_two_acts() {
    let mut sim = ironclad("LEECH0");
    assert!(allowed(&sim, EventId::BrainLeech));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::BrainLeech));
    sim.g.act_index = 2;
    assert!(!allowed(&sim, EventId::BrainLeech));
}

#[test]
fn brain_leech_share_knowledge_picks_one_of_five_character_cards() {
    let mut sim = ironclad("LEECH1");
    let deck_before = deck_ids(&sim);
    let hp_before = hp_of(&sim);
    sim.debug_enter_event(EventId::BrainLeech);
    assert_eq!(option_keys(&sim), ["BRAIN_LEECH.pages.INITIAL.options.SHARE_KNOWLEDGE", "BRAIN_LEECH.pages.INITIAL.options.RIP"]);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::SimpleGridForRewards);
    let offered = choice_cards(&sim);
    assert_eq!(offered.len(), 5);
    for (i, c) in offered.iter().enumerate() {
        assert_eq!(c.def().pool, Some(CardPoolId::IroncladCardPool));
        assert!(!offered[..i].contains(c), "duplicate {c:?}");
    }
    // Not cancelable.
    assert!(!sim.legal_actions().contains(&Action::Skip));
    sel(&mut sim, 3);
    assert_eq!(sim.context(), Context::Map);
    let mut expected = deck_before;
    expected.push(offered[3]);
    assert_eq!(deck_ids(&sim), expected);
    assert_eq!(hp_of(&sim), hp_before);
}

#[test]
fn brain_leech_rip_costs_5_hp_for_a_colorless_card_reward() {
    let mut sim = ironclad("LEECH2");
    set_hp(&mut sim, 40, 80);
    let deck_before = deck_ids(&sim);
    sim.debug_enter_event(EventId::BrainLeech);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (35, 80));
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items.len(), 1);
    let ChoiceItem::CardPack(pack) = &req.items[0] else { panic!("expected a card reward") };
    let pack: Vec<CardId> = pack.iter().map(|c| sim.g.card(*c).id).collect();
    assert_eq!(pack.len(), 3);
    assert!(pack.iter().all(|c| c.def().pool == Some(CardPoolId::ColorlessCardPool)));
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::CardReward);
    sel(&mut sim, 2);
    assert_eq!(sim.context(), Context::Map);
    let mut expected = deck_before;
    expected.push(pack[2]);
    assert_eq!(deck_ids(&sim), expected);
}

// ------------------------------------------------------------------ Bugslayer

#[test]
fn bugslayer_adds_exterminate_or_squash() {
    for (idx, card) in [(0, CardId::Exterminate), (1, CardId::Squash)] {
        let mut sim = ironclad("BUGS");
        let n = sim.g.players[0].deck.len();
        sim.debug_enter_event(EventId::Bugslayer);
        assert_eq!(option_keys(&sim), ["BUGSLAYER.pages.INITIAL.options.EXTERMINATION", "BUGSLAYER.pages.INITIAL.options.SQUASH"]);
        sel(&mut sim, idx);
        assert_eq!(sim.context(), Context::Map);
        assert_eq!(sim.g.players[0].deck.len(), n + 1);
        assert_eq!(deck_ids(&sim).last(), Some(&card));
    }
}

// ------------------------------------------------------------------ ByrdonisNest

#[test]
fn byrdonis_nest_is_not_allowed_with_an_event_pet() {
    let mut sim = ironclad("NEST0");
    assert!(allowed(&sim, EventId::ByrdonisNest));
    run::add_starting_card(&mut sim.g, PlayerId::P0, CardId::ByrdonisEgg);
    assert!(!allowed(&sim, EventId::ByrdonisNest));
    for relic in [RelicId::Byrdpip, RelicId::PaelsLegion] {
        let mut sim = ironclad("NEST0");
        add_relic_silently(&mut sim.g, PlayerId::P0, RelicId::Anchor);
        assert!(allowed(&sim, EventId::ByrdonisNest));
        add_relic_silently(&mut sim.g, PlayerId::P0, relic);
        assert!(!allowed(&sim, EventId::ByrdonisNest));
    }
}

#[test]
fn byrdonis_nest_eat_gains_7_max_hp() {
    let mut sim = ironclad("NEST1");
    set_hp(&mut sim, 30, 80);
    sim.debug_enter_event(EventId::ByrdonisNest);
    assert_eq!(option_keys(&sim), ["BYRDONIS_NEST.pages.INITIAL.options.EAT", "BYRDONIS_NEST.pages.INITIAL.options.TAKE"]);
    sel(&mut sim, 0);
    assert_eq!(hp_of(&sim), (37, 87));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn byrdonis_nest_take_adds_the_egg() {
    let mut sim = ironclad("NEST2");
    set_hp(&mut sim, 30, 80);
    let n = sim.g.players[0].deck.len();
    sim.debug_enter_event(EventId::ByrdonisNest);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (30, 80));
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(deck_ids(&sim).last(), Some(&CardId::ByrdonisEgg));
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ ColorfulPhilosophers

/// The three pools on offer: the other characters' pools in colour order, minus one random one.
fn philosopher_pools(sim: &Sim) -> Vec<CardPoolId> {
    let order =
        [CardPoolId::NecrobinderCardPool, CardPoolId::IroncladCardPool, CardPoolId::RegentCardPool, CardPoolId::SilentCardPool, CardPoolId::DefectCardPool];
    let own = sim.g.players[0].character.def().card_pool;
    let mut list: Vec<CardPoolId> = order.into_iter().filter(|p| Some(*p) != own).collect();
    assert_eq!(list.len(), 4);
    let i = event_rng(sim, EventId::ColorfulPhilosophers).next_int(4);
    list.remove(i as usize);
    list
}

fn color(pool: CardPoolId) -> &'static str {
    match pool {
        CardPoolId::NecrobinderCardPool => "NECROBINDER",
        CardPoolId::IroncladCardPool => "IRONCLAD",
        CardPoolId::RegentCardPool => "REGENT",
        CardPoolId::SilentCardPool => "SILENT",
        CardPoolId::DefectCardPool => "DEFECT",
        other => panic!("{other:?}"),
    }
}

#[test]
fn colorful_philosophers_offers_three_other_colours() {
    for (seed, character) in [("PHIL1", CharacterId::Ironclad), ("PHIL2", CharacterId::Necrobinder), ("PHIL3", CharacterId::Defect), ("PHIL4", CharacterId::Silent)] {
        let mut sim = at_map(seed, character);
        assert!(allowed(&sim, EventId::ColorfulPhilosophers));
        let pools = philosopher_pools(&sim);
        sim.debug_enter_event(EventId::ColorfulPhilosophers);
        assert_eq!(page(&sim), "COLORFUL_PHILOSOPHERS.pages.INITIAL.description");
        let expected: Vec<String> = pools.iter().map(|p| format!("COLORFUL_PHILOSOPHERS.pages.INITIAL.options.{}", color(*p))).collect();
        assert_eq!(option_keys(&sim), expected);
        assert_eq!(event::var_int(&sim.g, "Cards"), 3);
    }
}

#[test]
fn colorful_philosophers_rewards_common_uncommon_and_rare_cards_of_the_colour() {
    for pick in 0..3u16 {
        let mut sim = ironclad("PHIL5");
        let pool = philosopher_pools(&sim)[pick as usize];
        let n = sim.g.players[0].deck.len();
        sim.debug_enter_event(EventId::ColorfulPhilosophers);
        sel(&mut sim, pick);
        assert_eq!(kind(&sim), SelectKind::Rewards);
        let (req, _) = sim.pending_choice().unwrap();
        assert_eq!(req.items.len(), 3);
        let mut packs = Vec::new();
        for (item, rarity) in req.items.iter().zip([CardRarity::Common, CardRarity::Uncommon, CardRarity::Rare]) {
            let ChoiceItem::CardPack(cards) = item else { panic!("expected a card reward, got {item:?}") };
            let ids: Vec<CardId> = cards.iter().map(|c| sim.g.card(*c).id).collect();
            assert_eq!(ids.len(), 3);
            for (i, c) in ids.iter().enumerate() {
                assert_eq!(c.def().pool, Some(pool));
                assert_eq!(c.def().rarity, rarity);
                assert!(!ids[..i].contains(c));
            }
            packs.push(ids);
        }
        // Take a card from the rare reward, skip the rest.
        sel(&mut sim, 2);
        assert_eq!(kind(&sim), SelectKind::CardReward);
        sel(&mut sim, 1);
        assert_eq!(kind(&sim), SelectKind::Rewards);
        assert_eq!(sim.pending_choice().unwrap().0.items.len(), 2);
        sim.step(Action::Skip);
        assert_eq!(sim.context(), Context::Map);
        assert_eq!(sim.g.players[0].deck.len(), n + 1);
        assert_eq!(deck_ids(&sim).last(), Some(&packs[2][1]));
    }
}

// ------------------------------------------------------------------ ColossalFlower

#[test]
fn colossal_flower_is_allowed_with_19_hp() {
    let mut sim = ironclad("FLOWER0");
    set_hp(&mut sim, 19, 80);
    assert!(allowed(&sim, EventId::ColossalFlower));
    set_hp(&mut sim, 18, 80);
    assert!(!allowed(&sim, EventId::ColossalFlower));
}

fn flower(seed: &str) -> Sim {
    let mut sim = ironclad(seed);
    set_hp(&mut sim, 50, 80);
    sim.g.players[0].gold = 100;
    sim.debug_enter_event(EventId::ColossalFlower);
    assert_eq!(page(&sim), "COLOSSAL_FLOWER.pages.INITIAL.description");
    assert_eq!(
        option_keys(&sim),
        ["COLOSSAL_FLOWER.pages.INITIAL.options.EXTRACT_CURRENT_PRIZE_1", "COLOSSAL_FLOWER.pages.INITIAL.options.REACH_DEEPER_1"]
    );
    assert_eq!((event::var_int(&sim.g, "Prize1"), event::var_int(&sim.g, "Prize2"), event::var_int(&sim.g, "Prize3")), (35, 75, 135));
    sim
}

#[test]
fn colossal_flower_extract_first_prize() {
    let mut sim = flower("FLOWER1");
    sel(&mut sim, 0);
    assert_eq!((sim.g.players[0].gold, sim.g.creatures[0].hp), (135, 50));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn colossal_flower_reach_once_then_extract() {
    let mut sim = flower("FLOWER2");
    sel(&mut sim, 1);
    assert_eq!((sim.g.players[0].gold, sim.g.creatures[0].hp), (100, 45));
    assert_eq!(page(&sim), "COLOSSAL_FLOWER.pages.REACH_DEEPER_1.description");
    assert_eq!(
        option_keys(&sim),
        ["COLOSSAL_FLOWER.pages.REACH_DEEPER_1.options.EXTRACT_CURRENT_PRIZE_2", "COLOSSAL_FLOWER.pages.REACH_DEEPER_1.options.REACH_DEEPER_2"]
    );
    sel(&mut sim, 0);
    assert_eq!((sim.g.players[0].gold, sim.g.creatures[0].hp), (175, 45));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn colossal_flower_reach_twice_then_extract_instead() {
    let mut sim = flower("FLOWER3");
    sel(&mut sim, 1);
    sel(&mut sim, 1);
    assert_eq!((sim.g.players[0].gold, sim.g.creatures[0].hp), (100, 39));
    assert_eq!(page(&sim), "COLOSSAL_FLOWER.pages.REACH_DEEPER_2.description");
    assert_eq!(
        option_keys(&sim),
        ["COLOSSAL_FLOWER.pages.REACH_DEEPER_2.options.EXTRACT_INSTEAD", "COLOSSAL_FLOWER.pages.REACH_DEEPER_2.options.POLLINOUS_CORE"]
    );
    sel(&mut sim, 0);
    assert_eq!((sim.g.players[0].gold, sim.g.creatures[0].hp), (235, 39));
    assert!(sim.g.players[0].relics.is_empty());
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn colossal_flower_pollinous_core_costs_18_hp_in_total() {
    let mut sim = flower("FLOWER4");
    sel(&mut sim, 1);
    sel(&mut sim, 1);
    sel(&mut sim, 1);
    assert_eq!((sim.g.players[0].gold, sim.g.creatures[0].hp), (100, 32));
    assert!(has_relic(&sim, RelicId::PollinousCore));
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ DollRoom

const DOLLS_SORTED: [RelicId; 3] = [RelicId::BingBong, RelicId::DaughterOfTheWind, RelicId::MrStruggles];

#[test]
fn doll_room_is_allowed_in_act_2_only() {
    let mut sim = ironclad("DOLL0");
    assert!(!allowed(&sim, EventId::DollRoom));
    sim.g.act_index = 1;
    assert!(allowed(&sim, EventId::DollRoom));
    sim.g.act_index = 2;
    assert!(!allowed(&sim, EventId::DollRoom));
    // Model-id order used by the stable shuffle.
    assert!(DOLLS_SORTED[0].sort_rank() < DOLLS_SORTED[1].sort_rank() && DOLLS_SORTED[1].sort_rank() < DOLLS_SORTED[2].sort_rank());
}

fn doll_room(seed: &str) -> Sim {
    let mut sim = ironclad(seed);
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::DollRoom);
    assert_eq!(
        option_keys(&sim),
        ["DOLL_ROOM.pages.INITIAL.options.RANDOM", "DOLL_ROOM.pages.INITIAL.options.TAKE_SOME_TIME", "DOLL_ROOM.pages.INITIAL.options.EXAMINE"]
    );
    assert_eq!((event::var_int(&sim.g, "TakeTimeHpLoss"), event::var_int(&sim.g, "ExamineHpLoss")), (5, 15));
    sim
}

#[test]
fn doll_room_random_takes_a_doll_for_free() {
    let mut seen = Vec::new();
    for seed in ["DOLL1", "DOLL2", "DOLL3", "DOLL4", "DOLL5", "DOLL6"] {
        let mut sim = doll_room(seed);
        // Declaration order of `_dolls`.
        let dolls = [RelicId::DaughterOfTheWind, RelicId::MrStruggles, RelicId::BingBong];
        let expected = dolls[event_rng(&sim, EventId::DollRoom).next_int(3) as usize];
        sel(&mut sim, 0);
        assert_eq!(sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(), [expected]);
        assert_eq!(sim.g.creatures[0].hp, 50);
        assert_eq!(sim.context(), Context::Map);
        if !seen.contains(&expected) {
            seen.push(expected);
        }
    }
    assert!(seen.len() >= 2, "the seeds should not all give the same doll");
}

#[test]
fn doll_room_take_some_time_shows_two_dolls_for_5_hp() {
    for pick in 0..2u16 {
        let mut sim = doll_room("DOLL7");
        let mut shuffled = DOLLS_SORTED.to_vec();
        event_rng(&sim, EventId::DollRoom).shuffle(&mut shuffled);
        sel(&mut sim, 1);
        assert_eq!(sim.g.creatures[0].hp, 45);
        assert_eq!(page(&sim), "DOLL_ROOM.pages.TAKE_SOME_TIME.description");
        let relics: Vec<RelicId> = options(&sim).into_iter().map(|o| o.2.unwrap()).collect();
        assert_eq!(relics, shuffled[..2]);
        sel(&mut sim, pick);
        assert_eq!(sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(), [shuffled[pick as usize]]);
        assert_eq!(sim.g.creatures[0].hp, 45);
        assert_eq!(sim.context(), Context::Map);
    }
}

#[test]
fn doll_room_examine_shows_all_dolls_for_15_hp() {
    for pick in 0..3u16 {
        let mut sim = doll_room("DOLL8");
        let mut shuffled = DOLLS_SORTED.to_vec();
        event_rng(&sim, EventId::DollRoom).shuffle(&mut shuffled);
        sel(&mut sim, 2);
        assert_eq!(sim.g.creatures[0].hp, 35);
        assert_eq!(page(&sim), "DOLL_ROOM.pages.EXAMINE.description");
        let relics: Vec<RelicId> = options(&sim).into_iter().map(|o| o.2.unwrap()).collect();
        assert_eq!(relics, shuffled);
        sel(&mut sim, pick);
        assert_eq!(sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(), [shuffled[pick as usize]]);
        assert_eq!(sim.context(), Context::Map);
    }
}

#[test]
fn doll_room_lethal_examine_ends_the_run() {
    let mut sim = ironclad("DOLL9");
    set_hp(&mut sim, 15, 80);
    sim.debug_enter_event(EventId::DollRoom);
    sel(&mut sim, 2);
    assert!(sim.g.lost);
    assert!(sim.pending_choice().is_none());
    assert!(sim.g.players[0].relics.is_empty());
}

// ------------------------------------------------------------------ DoorsOfLightAndDark

#[test]
fn doors_light_upgrades_two_random_upgradable_cards() {
    let mut sim = ironclad("DOORS1");
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 1), (CardId::Bash, 0), (CardId::Anger, 0), (CardId::ShrugItOff, 0)]);
    let upgradable = vec![deck[0], deck[2], deck[3], deck[4]];
    let mut rng = event_rng(&sim, EventId::DoorsOfLightAndDark);
    let expected: Vec<CardUid> = stable_shuffled(&sim, upgradable, &mut rng).into_iter().take(2).collect();
    sim.debug_enter_event(EventId::DoorsOfLightAndDark);
    assert_eq!(option_keys(&sim), ["DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.options.LIGHT", "DOORS_OF_LIGHT_AND_DARK.pages.INITIAL.options.DARK"]);
    assert_eq!(event::var_int(&sim.g, "Cards"), 2);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    for &c in &deck {
        let want = if c == deck[1] || expected.contains(&c) { 1 } else { 0 };
        assert_eq!(sim.g.card(c).upgrade, want, "{:?}", sim.g.card(c).id);
    }
}

#[test]
fn doors_light_with_one_upgradable_card() {
    let mut sim = ironclad("DOORS2");
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 1), (CardId::DefendIronclad, 1), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::DoorsOfLightAndDark);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert!(deck.iter().all(|c| sim.g.card(*c).upgrade == 1));
}

#[test]
fn doors_dark_removes_a_chosen_card() {
    let mut sim = ironclad("DOORS3");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::DoorsOfLightAndDark);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    pick_card(&mut sim, CardId::DefendIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::Bash]);
}

// ------------------------------------------------------------------ DrowningBeacon

#[test]
fn drowning_beacon_bottle_offers_glowwater() {
    let mut sim = ironclad("BEACON1");
    set_hp(&mut sim, 50, 80);
    sim.debug_enter_event(EventId::DrowningBeacon);
    assert_eq!(option_keys(&sim), ["DROWNING_BEACON.pages.INITIAL.options.BOTTLE", "DROWNING_BEACON.pages.INITIAL.options.CLIMB"]);
    assert_eq!(event::var_int(&sim.g, "HpLoss"), 13);
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    assert_eq!(sim.pending_choice().unwrap().0.items, [ChoiceItem::Potion(PotionId::GlowwaterPotion)]);
    sel(&mut sim, 0);
    assert_eq!(sim.g.players[0].potions.iter().flatten().map(|p| p.id).collect::<Vec<_>>(), [PotionId::GlowwaterPotion]);
    assert_eq!(hp_of(&sim), (50, 80));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn drowning_beacon_climb_loses_13_max_hp_for_fresnel_lens() {
    for (hp, expected) in [(80, (67, 67)), (50, (50, 67)), (70, (67, 67))] {
        let mut sim = ironclad("BEACON2");
        set_hp(&mut sim, hp, 80);
        sim.debug_enter_event(EventId::DrowningBeacon);
        sel(&mut sim, 1);
        assert_eq!(hp_of(&sim), expected);
        assert!(has_relic(&sim, RelicId::FresnelLens));
        assert_eq!(sim.context(), Context::Map);
    }
}

// ------------------------------------------------------------------ FieldOfManSizedHoles

fn enchantment_of(sim: &Sim, c: CardUid) -> Option<(EnchantmentId, i32)> {
    sim.g.card(c).enchant.as_ref().map(|e| (e.id, e.amount))
}

#[test]
fn field_of_man_sized_holes_is_allowed_with_an_enchantable_card() {
    let mut sim = ironclad("HOLES0");
    assert!(allowed(&sim, EventId::FieldOfManSizedHoles));
    set_deck(&mut sim, &[(CardId::Decay, 0), (CardId::Normality, 0)]);
    assert!(!allowed(&sim, EventId::FieldOfManSizedHoles));
    let deck = set_deck(&mut sim, &[(CardId::Decay, 0), (CardId::StrikeIronclad, 0)]);
    assert!(allowed(&sim, EventId::FieldOfManSizedHoles));
    // A card that already carries another enchantment cannot take Perfect Fit.
    core::cmd::card::enchant(&mut sim.g, EnchantmentId::Sharp, deck[1], Dec::from_i32(1));
    assert!(!allowed(&sim, EventId::FieldOfManSizedHoles));
}

#[test]
fn field_of_man_sized_holes_resist_removes_two_cards_and_adds_normality() {
    let mut sim = ironclad("HOLES1");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Anger, 0)]);
    sim.debug_enter_event(EventId::FieldOfManSizedHoles);
    assert_eq!(
        option_keys(&sim),
        ["FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.options.RESIST", "FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.options.ENTER_YOUR_HOLE"]
    );
    assert_eq!((event::var_int(&sim.g, "Gold"), event::var_int(&sim.g, "Cards")), (75, 2));
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    pick_card(&mut sim, CardId::StrikeIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::DefendIronclad, CardId::Anger, CardId::Normality]);
}

#[test]
fn field_of_man_sized_holes_enter_enchants_a_card_with_perfect_fit() {
    let mut sim = ironclad("HOLES2");
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::Decay, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::FieldOfManSizedHoles);
    sel(&mut sim, 1);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    // The curse cannot be enchanted.
    assert_eq!(choice_cards(&sim), [CardId::StrikeIronclad, CardId::Bash]);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[2]), Some((EnchantmentId::PerfectFit, 1)));
    assert_eq!(enchantment_of(&sim, deck[0]), None);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, CardId::Decay, CardId::Bash]);
}

// ------------------------------------------------------------------ GraveOfTheForgotten

/// An Ironclad card that exhausts (Soul's Power needs a card with Exhaust).
fn exhaust_card() -> CardId {
    let c = CardId::ALL
        .iter()
        .copied()
        .find(|c| c.def().pool == Some(CardPoolId::IroncladCardPool) && c.def().keywords.contains(Keywords::EXHAUST) && c.def().ty != CardType::Power)
        .expect("an Ironclad card with Exhaust");
    c
}

#[test]
fn grave_of_the_forgotten_is_allowed_with_an_exhaust_card() {
    let mut sim = ironclad("GRAVE0");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0)]);
    assert!(!allowed(&sim, EventId::GraveOfTheForgotten));
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (exhaust_card(), 0)]);
    assert!(allowed(&sim, EventId::GraveOfTheForgotten));
}

#[test]
fn grave_of_the_forgotten_confront_adds_decay_and_enchants() {
    let mut sim = ironclad("GRAVE1");
    let ex = exhaust_card();
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (ex, 0), (ex, 0)]);
    sim.debug_enter_event(EventId::GraveOfTheForgotten);
    assert_eq!(
        options(&sim),
        [
            ("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.CONFRONT".to_string(), false, None),
            ("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.ACCEPT".to_string(), false, None)
        ]
    );
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    assert_eq!(choice_cards(&sim), [ex, ex]);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::StrikeIronclad, ex, ex, CardId::Decay]);
    assert_eq!(enchantment_of(&sim, deck[2]), Some((EnchantmentId::SoulsPower, 1)));
    assert_eq!(enchantment_of(&sim, deck[1]), None);
    // Soul's Power removes Exhaust.
    assert!(!sim.g.card(deck[2]).keywords.contains(Keywords::EXHAUST));
    assert!(sim.g.card(deck[1]).keywords.contains(Keywords::EXHAUST));
    assert!(sim.g.players[0].relics.is_empty());
}

#[test]
fn grave_of_the_forgotten_confront_with_one_candidate_needs_no_choice() {
    let mut sim = ironclad("GRAVE2");
    let deck = set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (exhaust_card(), 0)]);
    sim.debug_enter_event(EventId::GraveOfTheForgotten);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(enchantment_of(&sim, deck[1]), Some((EnchantmentId::SoulsPower, 1)));
    assert_eq!(count(&sim, CardId::Decay), 1);
}

#[test]
fn grave_of_the_forgotten_accept_grants_forgotten_soul() {
    let mut sim = ironclad("GRAVE3");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (exhaust_card(), 0)]);
    sim.debug_enter_event(EventId::GraveOfTheForgotten);
    sel(&mut sim, 1);
    assert_eq!(sim.context(), Context::Map);
    assert!(has_relic(&sim, RelicId::ForgottenSoul));
    assert_eq!(sim.g.players[0].deck.len(), 2);
    assert!(sim.g.players[0].deck.iter().all(|c| sim.g.card(*c).enchant.is_none()));
}

#[test]
fn grave_of_the_forgotten_confront_is_locked_without_an_enchantable_card() {
    let mut sim = ironclad("GRAVE4");
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0)]);
    sim.debug_enter_event(EventId::GraveOfTheForgotten);
    assert_eq!(
        options(&sim),
        [
            ("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.CONFRONT_LOCKED".to_string(), true, None),
            ("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.ACCEPT".to_string(), false, None)
        ]
    );
    assert_eq!(sim.legal_actions(), [Action::Select { idx: 1 }]);
    sel(&mut sim, 1);
    assert!(has_relic(&sim, RelicId::ForgottenSoul));
}

// ------------------------------------------------------------------ HungryForMushrooms

#[test]
fn hungry_for_mushrooms_grants_the_chosen_mushroom() {
    for (idx, relic) in [(0, RelicId::BigMushroom), (1, RelicId::FragrantMushroom)] {
        let mut sim = ironclad("SHROOM");
        sim.debug_enter_event(EventId::HungryForMushrooms);
        assert_eq!(
            options(&sim),
            [
                ("HUNGRY_FOR_MUSHROOMS.pages.INITIAL.options.BIG_MUSHROOM".to_string(), false, Some(RelicId::BigMushroom)),
                ("HUNGRY_FOR_MUSHROOMS.pages.INITIAL.options.FRAGRANT_MUSHROOM".to_string(), false, Some(RelicId::FragrantMushroom))
            ]
        );
        sel(&mut sim, idx);
        assert_eq!(sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(), [relic]);
        // The relics' own pickup effects belong to the relic packages.
        assert!(matches!(sim.context(), Context::Map | Context::Choice(_)));
    }
}

// ------------------------------------------------------------------ InfestedAutomaton

#[test]
fn infested_automaton_study_adds_a_power() {
    for seed in ["AUTO1", "AUTO2", "AUTO3"] {
        let mut sim = ironclad(seed);
        let before = deck_ids(&sim);
        sim.debug_enter_event(EventId::InfestedAutomaton);
        assert_eq!(option_keys(&sim), ["INFESTED_AUTOMATON.pages.INITIAL.options.STUDY", "INFESTED_AUTOMATON.pages.INITIAL.options.TOUCH_CORE"]);
        sel(&mut sim, 0);
        assert_eq!(sim.context(), Context::Map);
        let after = deck_ids(&sim);
        assert_eq!(after.len(), before.len() + 1);
        assert_eq!(after[..before.len()], before[..]);
        let d = after.last().unwrap().def();
        assert_eq!(d.ty, CardType::Power);
        assert_eq!(d.pool, Some(CardPoolId::IroncladCardPool));
        // No upgrade roll for non-combat rewards.
        assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).upgrade, 0);
    }
}

#[test]
fn infested_automaton_touch_core_adds_a_zero_cost_card() {
    for (seed, character, pool) in [
        ("CORE1", CharacterId::Ironclad, CardPoolId::IroncladCardPool),
        ("CORE2", CharacterId::Silent, CardPoolId::SilentCardPool),
        ("CORE3", CharacterId::Defect, CardPoolId::DefectCardPool),
        ("CORE4", CharacterId::Ironclad, CardPoolId::IroncladCardPool),
    ] {
        let mut sim = at_map(seed, character);
        let n = sim.g.players[0].deck.len();
        sim.debug_enter_event(EventId::InfestedAutomaton);
        sel(&mut sim, 1);
        assert_eq!(sim.context(), Context::Map);
        assert_eq!(sim.g.players[0].deck.len(), n + 1);
        let d = deck_ids(&sim).last().unwrap().def();
        assert_eq!(d.cost, 0, "{:?}", d.id);
        assert!(!d.cost_x, "{:?}", d.id);
        assert_eq!(d.pool, Some(pool));
        assert!(matches!(d.rarity, CardRarity::Common | CardRarity::Uncommon | CardRarity::Rare));
    }
}

// ------------------------------------------------------------------ JungleMazeAdventure

/// (SoloGold, JoinForcesGold) as rolled by `CalculateVars`.
fn jungle_gold(sim: &Sim) -> (Dec, Dec) {
    let mut rng = event_rng(sim, EventId::JungleMazeAdventure);
    let solo = Dec::from_i32(150) + Dec::from_f32(rng.next_float_range(-15.0, 15.0));
    let join = Dec::from_i32(50) + Dec::from_f32(rng.next_float_range(-15.0, 15.0));
    (solo, join)
}

#[test]
fn jungle_maze_adventure_solo_quest_costs_18_hp() {
    for seed in ["MAZE1", "MAZE2", "MAZE3"] {
        let mut sim = ironclad(seed);
        set_hp(&mut sim, 50, 80);
        sim.g.players[0].gold = 10;
        let (solo, _) = jungle_gold(&sim);
        assert!(solo > Dec::from_i32(135) && solo < Dec::from_i32(165));
        sim.debug_enter_event(EventId::JungleMazeAdventure);
        assert_eq!(option_keys(&sim), ["JUNGLE_MAZE_ADVENTURE.pages.INITIAL.options.SOLO_QUEST", "JUNGLE_MAZE_ADVENTURE.pages.INITIAL.options.JOIN_FORCES"]);
        assert_eq!(event::var(&sim.g, "SoloGold"), solo);
        assert_eq!(event::var_int(&sim.g, "SoloHp"), 18);
        sel(&mut sim, 0);
        assert_eq!(sim.g.creatures[0].hp, 32);
        assert_eq!(sim.g.players[0].gold, 10 + solo.trunc_i32());
        assert_eq!(sim.context(), Context::Map);
    }
}

#[test]
fn jungle_maze_adventure_join_forces_gives_less_gold_for_free() {
    for seed in ["MAZE4", "MAZE5", "MAZE6"] {
        let mut sim = ironclad(seed);
        set_hp(&mut sim, 50, 80);
        sim.g.players[0].gold = 10;
        let (_, join) = jungle_gold(&sim);
        assert!(join > Dec::from_i32(35) && join < Dec::from_i32(65));
        sim.debug_enter_event(EventId::JungleMazeAdventure);
        assert_eq!(event::var(&sim.g, "JoinForcesGold"), join);
        sel(&mut sim, 1);
        assert_eq!(sim.g.creatures[0].hp, 50);
        assert_eq!(sim.g.players[0].gold, 10 + join.trunc_i32());
        assert_eq!(sim.context(), Context::Map);
    }
}

// ------------------------------------------------------------------ LostWisp

#[test]
fn lost_wisp_claim_takes_the_relic_and_a_curse() {
    let mut sim = ironclad("WISP1");
    sim.g.players[0].gold = 10;
    let before = deck_ids(&sim);
    sim.debug_enter_event(EventId::LostWisp);
    assert_eq!(option_keys(&sim), ["LOST_WISP.pages.INITIAL.options.CLAIM", "LOST_WISP.pages.INITIAL.options.SEARCH"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert!(has_relic(&sim, RelicId::LostWisp));
    let mut expected = before;
    expected.push(CardId::Decay);
    assert_eq!(deck_ids(&sim), expected);
    assert_eq!(sim.g.players[0].gold, 10);
}

#[test]
fn lost_wisp_search_gives_45_to_75_gold() {
    let mut golds = Vec::new();
    for seed in ["WISP2", "WISP3", "WISP4", "WISP5"] {
        let mut sim = ironclad(seed);
        sim.g.players[0].gold = 10;
        let n = sim.g.players[0].deck.len();
        let expected = 60 + event_rng(&sim, EventId::LostWisp).next_int_range(-15, 16);
        assert!((45..=75).contains(&expected));
        sim.debug_enter_event(EventId::LostWisp);
        assert_eq!(event::var_int(&sim.g, "Gold"), expected);
        sel(&mut sim, 1);
        assert_eq!(sim.context(), Context::Map);
        assert_eq!(sim.g.players[0].gold, 10 + expected);
        assert!(sim.g.players[0].relics.is_empty());
        assert_eq!(sim.g.players[0].deck.len(), n);
        golds.push(expected);
    }
    assert!(golds.iter().any(|g| *g != golds[0]));
}

// ------------------------------------------------------------------ LuminousChoir

#[test]
fn luminous_choir_is_allowed_with_149_gold_and_relics_left() {
    let mut sim = ironclad("CHOIR0");
    sim.g.players[0].gold = 149;
    assert!(allowed(&sim, EventId::LuminousChoir));
    sim.g.players[0].gold = 148;
    assert!(!allowed(&sim, EventId::LuminousChoir));
    sim.g.players[0].gold = 500;
    assert!(allowed(&sim, EventId::LuminousChoir));
    // A grab bag with only one rarity left still has relics (the pull falls through rarities).
    let rare: Vec<RelicId> = sim.g.players[0].relic_bag.deques.iter().find(|(r, _)| *r == RelicRarity::Rare).unwrap().1.clone();
    assert!(!rare.is_empty());
    for (r, d) in sim.g.players[0].relic_bag.deques.iter_mut() {
        if *r != RelicRarity::Rare {
            d.clear();
        }
    }
    assert!(allowed(&sim, EventId::LuminousChoir));
    for (_, d) in sim.g.players[0].relic_bag.deques.iter_mut() {
        d.clear();
    }
    assert!(!allowed(&sim, EventId::LuminousChoir));
}

fn choir_cost(sim: &Sim) -> i32 {
    149 - event_rng(sim, EventId::LuminousChoir).next_int_range(0, 50)
}

#[test]
fn luminous_choir_reach_into_the_flesh_removes_two_cards_for_spore_mind() {
    let mut sim = ironclad("CHOIR1");
    sim.g.players[0].gold = 300;
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Anger, 0)]);
    sim.debug_enter_event(EventId::LuminousChoir);
    assert_eq!(
        options(&sim),
        [
            ("LUMINOUS_CHOIR.pages.INITIAL.options.REACH_INTO_THE_FLESH".to_string(), false, None),
            ("LUMINOUS_CHOIR.pages.INITIAL.options.OFFER_TRIBUTE".to_string(), false, None)
        ]
    );
    sel(&mut sim, 0);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    pick_card(&mut sim, CardId::Anger);
    pick_card(&mut sim, CardId::StrikeIronclad);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(deck_ids(&sim), [CardId::DefendIronclad, CardId::Bash, CardId::SporeMind]);
    assert_eq!(sim.g.players[0].gold, 300);
    assert!(sim.g.players[0].relics.is_empty());
}

#[test]
fn luminous_choir_offer_tribute_buys_the_next_relic() {
    for seed in ["CHOIR2", "CHOIR3", "CHOIR4"] {
        let mut sim = ironclad(seed);
        sim.g.players[0].gold = 300;
        let cost = choir_cost(&sim);
        assert!((100..=149).contains(&cost));
        let expected = relic_bag::pull_next_relic_from_front(&mut sim.g.clone(), PlayerId::P0);
        let n = sim.g.players[0].deck.len();
        sim.debug_enter_event(EventId::LuminousChoir);
        assert_eq!(event::var_int(&sim.g, "Gold"), cost);
        sel(&mut sim, 1);
        assert_eq!(sim.g.players[0].gold, 300 - cost);
        assert_eq!(sim.g.players[0].relics.iter().map(|r| r.id).collect::<Vec<_>>(), [expected]);
        assert_eq!(sim.g.players[0].deck.len(), n);
        assert!(!sim.g.players[0].relic_bag.contains(expected));
    }
}

#[test]
fn luminous_choir_offer_tribute_is_locked_without_the_gold() {
    let mut sim = ironclad("CHOIR5");
    let cost = choir_cost(&sim);
    sim.g.players[0].gold = cost - 1;
    set_deck(&mut sim, &[(CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0)]);
    sim.debug_enter_event(EventId::LuminousChoir);
    assert_eq!(
        options(&sim),
        [
            ("LUMINOUS_CHOIR.pages.INITIAL.options.REACH_INTO_THE_FLESH".to_string(), false, None),
            ("LUMINOUS_CHOIR.pages.INITIAL.options.OFFER_TRIBUTE_LOCKED".to_string(), true, None)
        ]
    );
    assert_eq!(sim.legal_actions(), [Action::Select { idx: 0 }]);
    // Exactly enough gold unlocks it.
    let mut sim = ironclad("CHOIR5");
    sim.g.players[0].gold = cost;
    sim.debug_enter_event(EventId::LuminousChoir);
    assert!(!options(&sim)[1].1);
    sel(&mut sim, 1);
    assert_eq!(sim.g.players[0].gold, 0);
    assert_eq!(sim.g.players[0].relics.len(), 1);
}
