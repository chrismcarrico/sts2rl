//! Package `events-a`: the regular events named A-L.

mod common;
use common::*;
use sts2::core::dotnet::Rng;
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

fn set_hp(sim: &mut Sim, hp: i32, max_hp: i32) {
    sim.g.creatures[0].hp = hp;
    sim.g.creatures[0].max_hp = max_hp;
}

fn hp_of(sim: &Sim) -> (i32, i32) {
    (sim.g.creatures[0].hp, sim.g.creatures[0].max_hp)
}

fn has_relic(sim: &Sim, id: RelicId) -> bool {
    sim.g.player.relics.iter().any(|r| r.id == id)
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
    Rng::new(run::event_seed(&sim.g, id))
}

/// `StableShuffle` of deck cards: sort by (model id, upgrade), then shuffle.
fn stable_shuffled(sim: &Sim, mut cards: Vec<CardUid>, rng: &mut Rng) -> Vec<CardUid> {
    cards.sort_by_key(|c| (sim.g.card(*c).id.sort_rank(), sim.g.card(*c).upgrade));
    rng.shuffle(&mut cards);
    cards
}

const UU: ValueProp = ValueProp::UNBLOCKABLE.union(ValueProp::UNPOWERED);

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
    let ups: Vec<u8> = sim.g.player.deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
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
    let expected = sim.g.player_rngs[PStream::Rewards as usize].clone().next_item(&relic_bag::potion_options(&sim.g, &[])).unwrap();
    kill_dummy(&mut sim);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items, [ChoiceItem::Potion(expected)]);
    sel(&mut sim, 0);
    assert_eq!(sim.g.player.potions.iter().flatten().map(|p| p.id).collect::<Vec<_>>(), [expected]);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn battleworn_dummy_setting_2_upgrades_two_random_cards() {
    let mut sim = dummy_fight("DUMMY2", 1);
    let e = enemy(&sim, 0);
    assert_eq!(sim.g.monster(e).id, MonsterId::BattleFriendV2);
    assert_eq!(hp(&sim, e), 150);
    let mut rng = event_rng(&sim, EventId::BattlewornDummy);
    let expected: Vec<CardUid> = stable_shuffled(&sim, sim.g.player.deck.clone(), &mut rng).into_iter().take(2).collect();
    kill_dummy(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    let upgraded: Vec<CardUid> = sim.g.player.deck.iter().copied().filter(|c| sim.g.card(*c).upgrade == 1).collect();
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
    let expected = relic_bag::pull_next_relic_from_front(&mut sim.g.clone());
    kill_dummy(&mut sim);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!(sim.g.player.relics.iter().map(|r| r.id).collect::<Vec<_>>(), [expected]);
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
        assert!(sim.g.player.relics.is_empty());
        assert!(sim.g.player.potions.iter().all(|p| p.is_none()));
        assert!(sim.g.player.deck.iter().all(|c| sim.g.card(*c).upgrade == 0));
        assert_eq!(sim.g.player.deck.len(), 5);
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
        let n = sim.g.player.deck.len();
        sim.debug_enter_event(EventId::Bugslayer);
        assert_eq!(option_keys(&sim), ["BUGSLAYER.pages.INITIAL.options.EXTERMINATION", "BUGSLAYER.pages.INITIAL.options.SQUASH"]);
        sel(&mut sim, idx);
        assert_eq!(sim.context(), Context::Map);
        assert_eq!(sim.g.player.deck.len(), n + 1);
        assert_eq!(deck_ids(&sim).last(), Some(&card));
    }
}

// ------------------------------------------------------------------ ByrdonisNest

#[test]
fn byrdonis_nest_is_not_allowed_with_an_event_pet() {
    let mut sim = ironclad("NEST0");
    assert!(allowed(&sim, EventId::ByrdonisNest));
    run::add_starting_card(&mut sim.g, CardId::ByrdonisEgg);
    assert!(!allowed(&sim, EventId::ByrdonisNest));
    for relic in [RelicId::Byrdpip, RelicId::PaelsLegion] {
        let mut sim = ironclad("NEST0");
        add_relic_silently(&mut sim.g, RelicId::Anchor);
        assert!(allowed(&sim, EventId::ByrdonisNest));
        add_relic_silently(&mut sim.g, relic);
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
    let n = sim.g.player.deck.len();
    sim.debug_enter_event(EventId::ByrdonisNest);
    sel(&mut sim, 1);
    assert_eq!(hp_of(&sim), (30, 80));
    assert_eq!(sim.g.player.deck.len(), n + 1);
    assert_eq!(deck_ids(&sim).last(), Some(&CardId::ByrdonisEgg));
    assert_eq!(sim.context(), Context::Map);
}
