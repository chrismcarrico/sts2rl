//! Package `relics-event-b`: Ancient / Event relics N-Z (Neow's, Pael's, Orobas', Tanx's, Vakuu's ...).
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::exec::ChoiceItem;
use sts2::core::prelude::{card, combat, hook, run, CardCmd, CardPileCmd, CreatureCmd, Dec, PlayerCmd, PowerCmd, RelicCmd, RestOption, Reward};
use sts2::core::registry::{card_b, monster_b, relic_b};
use sts2::core::run::types::{AfterCombat, CardCreationFlags, CardCreationOptions, CardFilter, CardRewardAlt, Phase};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;
const BASH: CardId = CardId::Bash;

// ------------------------------------------------------------------ helpers

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().energy
}

fn state(sim: &Sim, id: RelicId) -> [i32; 6] {
    sim.g.player.relics.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no {id:?}")).state
}

fn set_state(sim: &mut Sim, id: RelicId, slot: usize, v: i32) {
    sim.g.player.relics.iter_mut().find(|r| r.id == id).unwrap().state[slot] = v;
}

fn has(sim: &Sim, id: RelicId) -> bool {
    sim.g.player.relics.iter().any(|r| r.id == id)
}

fn deck_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.player.deck.iter().map(|c| sim.g.card(*c).id).collect()
}

fn deck_count(sim: &Sim, id: CardId) -> usize {
    deck_ids(sim).iter().filter(|c| **c == id).count()
}

fn upgraded_in_deck(sim: &Sim) -> usize {
    sim.g.player.deck.iter().filter(|c| sim.g.card(**c).is_upgraded()).count()
}

fn enchanted_in_deck(sim: &Sim, e: EnchantmentId) -> Vec<(CardId, i32)> {
    sim.g.player.deck.iter().filter_map(|c| sim.g.card(*c).enchant.as_ref().filter(|x| x.id == e).map(|x| (sim.g.card(*c).id, x.amount))).collect()
}

/// A run (Ironclad unless stated) advanced past Neow to the map.
fn run_as(seed: &str, ch: CharacterId) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, ch, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim
}

fn new_run(seed: &str) -> Sim {
    run_as(seed, CharacterId::Ironclad)
}

/// Replaces the run deck (call on the map, with no choice pending).
fn set_deck(sim: &mut Sim, cards: &[(CardId, u8)]) {
    let old = sim.g.player.deck.clone();
    sim.with_cx(|cx| CardPileCmd::remove_from_deck(cx, &old));
    for &(id, up) in cards {
        let c = run::create_card(&mut sim.g, id);
        for _ in 0..up {
            CardCmd::upgrade(&mut sim.g, c);
        }
        sim.with_cx(|cx| CardPileCmd::add_to(cx, c, PileType::Deck).map(|_| ()));
    }
}

/// A run on the map with exactly this deck.
fn run_with_deck(seed: &str, cards: &[(CardId, u8)]) -> Sim {
    let mut sim = new_run(seed);
    set_deck(&mut sim, cards);
    sim
}

/// Obtains a relic whose pickup raises no player choice (on the map or in a sandbox).
fn obtain(sim: &mut Sim, id: RelicId) {
    sim.with_cx(|cx| RelicCmd::obtain(cx, id).map(|_| ()));
}

/// Starts a map-point style combat (rewards afterwards, then back to the map) without travelling.
fn start_room_combat(sim: &mut Sim, e: EncounterId) {
    assert_eq!(sim.context(), Context::Map);
    sim.with_cx(|cx| {
        cx.run_mut().room_type = e.def().room;
        cx.run_mut().after_combat = Some(AfterCombat::RoomRewards);
        run::start_room_combat(cx, e)
    });
    assert!(sim.in_combat());
}

/// Wins the current run combat from a real root: the enemies die to Doom-free, deck-independent Poison
/// at the start of their turn, so the reward flow runs inside `sim.step`.
fn win_combat(sim: &mut Sim) {
    let enemies = sim.g.combat().enemies.clone();
    for e in enemies {
        sim.g.creature_mut(e).hp = 1;
        sim.g.creature_mut(e).block = 0;
        apply_power(sim, e, PowerId::PoisonPower, 99);
    }
    sim.step(Action::EndTurn);
    assert!(!sim.in_combat() || sim.pending.is_some(), "combat did not end: {:?}", sim.context());
}

const EASY: EncounterId = EncounterId::NibbitsWeak;

/// Fights and wins `e`; leaves the rewards screen pending.
fn fight_to_rewards(sim: &mut Sim, e: EncounterId, extra: Vec<Reward>) {
    start_room_combat(sim, e);
    sim.g.run_mut().extra_rewards.extend(extra);
    win_combat(sim);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
}

fn reward_index(sim: &Sim, pred: impl Fn(&ChoiceItem) -> bool) -> u16 {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    req.items.iter().position(pred).unwrap_or_else(|| panic!("no such reward in {:?}", req.items)) as u16
}

/// Obtains `id` through a real reward flow, so that any choice its pickup raises goes through `sim.step`.
/// Afterwards the pickup's first choice (if any) is pending; otherwise the rewards screen is.
fn obtain_via_reward(sim: &mut Sim, id: RelicId) {
    fight_to_rewards(sim, EASY, vec![Reward::relic(id)]);
    let idx = reward_index(sim, |i| *i == ChoiceItem::Relic(id));
    sim.step(Action::Select { idx });
    assert!(has(sim, id));
}

/// Leaves any remaining screens (rewards) until the map is reached.
fn skip_to_map(sim: &mut Sim) {
    let mut n = 0;
    while sim.context() != Context::Map {
        assert!(sim.legal_actions().contains(&Action::Skip), "cannot skip in {:?}", sim.context());
        sim.step(Action::Skip);
        n += 1;
        assert!(n < 20);
    }
}

fn kind(sim: &Sim) -> SelectKind {
    match sim.context() {
        Context::Choice(k) => k,
        other => panic!("no choice pending: {other:?}"),
    }
}

fn select(sim: &mut Sim, idx: u16) {
    sim.step(Action::Select { idx });
}

fn ported(id: RelicId) -> bool {
    relic_b(id).ported()
}

fn damage_events(sim: &mut Sim, target: CreatureId) -> Vec<(i32, i32)> {
    sim.drain_events().into_iter().filter_map(|e| match e {
        LogEvent::Damage { target: t, blocked, unblocked, .. } if t == target => Some((blocked, unblocked)),
        _ => None,
    }).collect()
}

fn sandbox(deck: &[(CardId, u8)], relics: &[RelicId]) -> Sim {
    let mut sim = game("RELB", CharacterId::Ironclad, deck, relics);
    sim.log_enabled = true;
    sim
}

// ------------------------------------------------------------------ Neow's relics

#[test]
fn neows_talisman_upgrades_the_last_basic_strike_and_defend() {
    let mut sim = run_with_deck("TALISMAN", &[(STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (BASH, 0)]);
    obtain(&mut sim, RelicId::NeowsTalisman);
    let ups: Vec<u8> = sim.g.player.deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
    assert_eq!(ups, vec![0, 1, 0, 1, 0]);
}

#[test]
fn neows_torment_adds_neows_fury() {
    let mut sim = new_run("TORMENT");
    let n = sim.g.player.deck.len();
    obtain(&mut sim, RelicId::NeowsTorment);
    assert_eq!(sim.g.player.deck.len(), n + 1);
    assert_eq!(sim.g.card(*sim.g.player.deck.last().unwrap()).id, CardId::NeowsFury);
}

#[test]
fn neows_bones_offers_two_neow_relics_then_adds_a_curse() {
    let mut sim = run_with_deck("BONES", &of(STRIKE, 5));
    assert!(!ported(RelicId::NeowsBones), "blocked on rewards-skipping-disallowed");
    obtain_via_reward(&mut sim, RelicId::NeowsBones);
    // The pickup opens its own rewards screen with exactly 2 (`Relics`) Neow relics.
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    let offered: Vec<RelicId> = req.items.iter().map(|i| match i {
        ChoiceItem::Relic(r) => *r,
        other => panic!("unexpected {other:?}"),
    }).collect();
    assert_eq!(offered.len(), 2);
    assert!(!offered.contains(&RelicId::NeowsBones));
    assert_ne!(offered[0], offered[1]);
    // Take both through the screen; some of them raise their own choices.
    for r in offered {
        let Some((req, _)) = sim.pending_choice() else { break };
        if let Some(idx) = req.items.iter().position(|i| *i == ChoiceItem::Relic(r)) {
            if kind(&sim) == SelectKind::Rewards {
                select(&mut sim, idx as u16);
                assert!(has(&sim, r));
            }
        }
        let mut guard = 0;
        while sim.pending.is_some() && kind(&sim) != SelectKind::Rewards {
            let a = sim.legal_actions()[0];
            sim.step(a);
            guard += 1;
            assert!(guard < 200);
        }
    }
    let mut guard = 0;
    while sim.context() != Context::Map {
        let a = if sim.legal_actions().contains(&Action::Skip) { Action::Skip } else { sim.legal_actions()[0] };
        sim.step(a);
        guard += 1;
        assert!(guard < 200);
    }
    // Exactly 1 (`Curses`) curse that modifiers may generate.
    let curses: Vec<CardId> = deck_ids(&sim).into_iter().filter(|c| c.def().ty == CardType::Curse).collect();
    assert_eq!(curses.len(), 1, "{curses:?}");
    let allowed = [CardId::Clumsy, CardId::Debt, CardId::Decay, CardId::Doubt, CardId::Guilty, CardId::Injury, CardId::Normality, CardId::Regret, CardId::Shame, CardId::Writhe];
    assert!(allowed.contains(&curses[0]), "{curses:?}");
}

// ------------------------------------------------------------------ simple pickups

#[test]
fn new_leaf_transforms_one_chosen_card() {
    let mut sim = run_with_deck("LEAF", &[(STRIKE, 0), (DEF, 0), (BASH, 0)]);
    obtain_via_reward(&mut sim, RelicId::NewLeaf);
    assert_eq!(kind(&sim), SelectKind::DeckForTransformation);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max, req.option_count), (1, 1, 3));
    // Niche decides the replacement: predict it from the stream before answering.
    let mut niche = sim.g.rngs[Stream::Niche as usize].clone();
    let bash = sim.g.player.deck[2];
    let options = sts2::core::factory::default_transformation_options(&sim.g, bash, false);
    let expected = niche.next_item(&options).unwrap();
    pick_card(&mut sim, BASH);
    assert_eq!(deck_ids(&sim), vec![STRIKE, DEF, expected]);
    assert_ne!(expected, BASH);
    assert_eq!(expected.def().pool, Some(CardPoolId::IroncladCardPool));
}

#[test]
fn nutritious_oyster_gives_11_max_hp() {
    let mut sim = new_run("OYSTER");
    let (max, hp) = (sim.g.creature(P).max_hp, sim.g.creature(P).hp);
    obtain(&mut sim, RelicId::NutritiousOyster);
    assert_eq!(sim.g.creature(P).max_hp, max + 11);
    assert_eq!(sim.g.creature(P).hp, hp + 11);
}

#[test]
fn nutritious_soup_enchants_basic_strikes_only() {
    let mut sim = run_with_deck("SOUP", &[(STRIKE, 0), (DEF, 0), (STRIKE, 1), (CardId::TwinStrike, 0)]);
    obtain(&mut sim, RelicId::NutritiousSoup);
    assert_eq!(enchanted_in_deck(&sim, EnchantmentId::TezcatarasEmber), vec![(STRIKE, 1), (STRIKE, 1)]);
    assert!(sim.g.card(sim.g.player.deck[1]).enchant.is_none());
    // Twin Strike has the Strike tag but is not Basic.
    assert!(sim.g.card(sim.g.player.deck[3]).enchant.is_none());
}

#[test]
fn pomander_upgrades_one_chosen_card() {
    let mut sim = run_with_deck("POMANDER", &[(STRIKE, 0), (DEF, 0), (BASH, 0)]);
    obtain_via_reward(&mut sim, RelicId::Pomander);
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    assert_eq!(sim.pending_choice().unwrap().0.max, 1);
    pick_card(&mut sim, BASH);
    let ups: Vec<u8> = sim.g.player.deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
    assert_eq!(ups, vec![0, 0, 1]);
}

#[test]
fn precise_scissors_removes_one_card() {
    let mut sim = run_with_deck("SCISSORS", &[(STRIKE, 0), (DEF, 0), (BASH, 0)]);
    obtain_via_reward(&mut sim, RelicId::PreciseScissors);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    assert_eq!(sim.pending_choice().unwrap().0.max, 1);
    pick_card(&mut sim, DEF);
    assert_eq!(deck_ids(&sim), vec![STRIKE, BASH]);
}

#[test]
fn precarious_shears_removes_two_cards_and_deals_16() {
    let mut sim = run_with_deck("SHEARS", &[(STRIKE, 0), (DEF, 0), (BASH, 0)]);
    sim.log_enabled = true;
    obtain_via_reward(&mut sim, RelicId::PrecariousShears);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    assert_eq!(sim.pending_choice().unwrap().0.max, 2);
    pick_card(&mut sim, DEF);
    let hp = sim.g.creature(P).hp;
    sim.drain_events();
    pick_card(&mut sim, STRIKE);
    assert_eq!(deck_ids(&sim), vec![BASH]);
    assert_eq!(damage_events(&mut sim, P), vec![(0, 16)]);
    assert_eq!(sim.g.creature(P).hp, hp - 16);
}

#[test]
fn preserved_fog_removes_three_cards_and_adds_folly() {
    let mut sim = run_with_deck("FOG", &[(STRIKE, 0), (DEF, 0), (BASH, 0), (STRIKE, 0)]);
    obtain_via_reward(&mut sim, RelicId::PreservedFog);
    assert_eq!(sim.pending_choice().unwrap().0.max, 3);
    select(&mut sim, 0);
    select(&mut sim, 1);
    select(&mut sim, 2);
    assert_eq!(deck_ids(&sim), vec![STRIKE, CardId::Folly]);
}

#[test]
fn pandoras_box_transforms_every_basic_strike_and_defend() {
    let mut sim = run_with_deck("PANDORA", &[(STRIKE, 0), (DEF, 0), (BASH, 0), (STRIKE, 1)]);
    let mut niche = sim.g.rngs[Stream::Niche as usize].clone();
    let expected: Vec<CardId> = [0usize, 1, 3]
        .iter()
        .map(|i| {
            let options = sts2::core::factory::default_transformation_options(&sim.g, sim.g.player.deck[*i], false);
            niche.next_item(&options).unwrap()
        })
        .collect();
    obtain(&mut sim, RelicId::PandorasBox);
    // Bash is Basic but neither Strike nor Defend; replacements are appended in deck order.
    assert_eq!(deck_ids(&sim), vec![BASH, expected[0], expected[1], expected[2]]);
    assert!(deck_ids(&sim)[1..].iter().all(|c| matches!(c.def().rarity, CardRarity::Common | CardRarity::Uncommon | CardRarity::Rare)));
    assert_eq!(sim.g.rngs[Stream::Niche as usize], niche);
}

#[test]
fn phial_holster_adds_a_slot_and_two_potions() {
    let mut sim = new_run("HOLSTER");
    let slots = sim.g.player.potions.len();
    let had = sim.g.player.potions.iter().flatten().count();
    let mut rng = sim.g.rngs[Stream::CombatPotionGeneration as usize].clone();
    let expected = run::relic_bag::create_random_potions(run::relic_bag::potion_options(&sim.g, &[]), 2, &mut rng);
    obtain(&mut sim, RelicId::PhialHolster);
    assert_eq!(sim.g.player.potions.len(), slots + 1);
    let got: Vec<PotionId> = sim.g.player.potions.iter().flatten().map(|p| p.id).collect();
    assert_eq!(got.len(), had + 2);
    assert_eq!(&got[had..], &[expected[0].unwrap(), expected[1].unwrap()]);
    assert_eq!(sim.g.rngs[Stream::CombatPotionGeneration as usize], rng);
}

// ------------------------------------------------------------------ Pael's relics

#[test]
fn paels_blood_draws_one_more_card_every_turn() {
    let mut sim = sandbox(&of(STRIKE, 14), &[RelicId::PaelsBlood]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(sim.g.combat().hand.len(), 6);
    end_turns(&mut sim, 1);
    assert_eq!(sim.g.combat().hand.len(), 6);
}

#[test]
fn paels_claw_enchants_every_enchantable_card_with_goopy() {
    let mut sim = run_with_deck("CLAW", &[(STRIKE, 0), (DEF, 0), (BASH, 0), (DEF, 1), (CardId::Clumsy, 0)]);
    obtain(&mut sim, RelicId::PaelsClaw);
    let expected: Vec<(CardId, i32)> = sim
        .g
        .player
        .deck
        .iter()
        .filter(|c| sim.g.card(**c).enchant.is_some())
        .map(|c| (sim.g.card(*c).id, 1))
        .collect();
    let got = enchanted_in_deck(&sim, EnchantmentId::Goopy);
    assert_eq!(got, expected);
    // Goopy goes on Defend cards only; every Defend in the deck gets it, not just 3 cards.
    assert_eq!(got, vec![(DEF, 1), (DEF, 1)]);
}

#[test]
fn paels_flesh_gives_energy_from_turn_3() {
    let mut sim = sandbox(&of(DEF, 10), &[RelicId::PaelsFlesh]);
    fight(&mut sim, &[DUMMY]);
    let r = sim.g.player.relics[0].uid;
    assert_eq!(en(&sim), 3);
    assert_eq!(relic_b(RelicId::PaelsFlesh).display_amount(&sim.g, r), Some(1));
    end_turns(&mut sim, 1);
    assert_eq!(en(&sim), 3);
    end_turns(&mut sim, 1);
    assert_eq!(en(&sim), 4);
    assert_eq!(relic_b(RelicId::PaelsFlesh).display_amount(&sim.g, r), None);
    end_turns(&mut sim, 1);
    assert_eq!(en(&sim), 4);
}

#[test]
fn paels_growth_enchants_a_chosen_card_with_clone_4_and_adds_the_clone_rest_option() {
    let mut sim = run_with_deck("GROWTH", &[(STRIKE, 0), (DEF, 0), (BASH, 0)]);
    obtain_via_reward(&mut sim, RelicId::PaelsGrowth);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    assert_eq!(sim.pending_choice().unwrap().0.max, 1);
    pick_card(&mut sim, BASH);
    assert_eq!(enchanted_in_deck(&sim, EnchantmentId::Clone), vec![(BASH, 4)]);
    skip_to_map(&mut sim);
    let options = sim.with_cx(|cx| run::rest::generate_options(cx));
    assert_eq!(options, vec![RestOption::Heal, RestOption::Smith { count: 1 }, RestOption::Clone]);
}

#[test]
fn paels_horn_adds_two_relax() {
    let mut sim = new_run("HORN");
    let n = sim.g.player.deck.len();
    obtain(&mut sim, RelicId::PaelsHorn);
    assert_eq!(sim.g.player.deck.len(), n + 2);
    assert_eq!(deck_count(&sim, CardId::Relax), 2);
}

#[test]
fn paels_tears_gives_2_energy_after_a_turn_with_leftover_energy() {
    let mut sim = sandbox(&of(STRIKE, 10), &[RelicId::PaelsTears]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(en(&sim), 3);
    end_turns(&mut sim, 1);
    assert_eq!(state(&sim, RelicId::PaelsTears)[0], 1);
    assert_eq!(en(&sim), 5);
    // Spend everything: no bonus next turn.
    for _ in 0..5 {
        let t = e0(&sim);
        play(&mut sim, STRIKE, Some(t));
    }
    assert_eq!(en(&sim), 0);
    end_turns(&mut sim, 1);
    assert_eq!(state(&sim, RelicId::PaelsTears)[0], 0);
    assert_eq!(en(&sim), 3);
}

#[test]
fn paels_eye_takes_one_extra_turn_when_no_card_was_played_and_exhausts_the_hand() {
    let mut sim = sandbox(&of(STRIKE, 12), &[RelicId::PaelsEye]);
    fight(&mut sim, &[MonsterId::SingleAttackMoveMonster]);
    let hp = player_hp(&sim);
    let t = e0(&sim);
    // Turn 1: a card was played, so the turn ends normally (hand is discarded, the enemy attacks).
    play(&mut sim, STRIKE, Some(t));
    end_turns(&mut sim, 1);
    assert_eq!(player_hp(&sim), hp - 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 0);
    assert_eq!(state(&sim, RelicId::PaelsEye)[0], 0);
    // Turn 2: nothing played -> hand exhausted, extra turn (the enemy does not act).
    end_turns(&mut sim, 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 5);
    assert_eq!(player_hp(&sim), hp - 1);
    assert_eq!(state(&sim, RelicId::PaelsEye)[0], 1);
    assert_eq!(sim.g.combat().side, CombatSide::Player);
    // Used up for this combat: the next empty turn ends normally.
    end_turns(&mut sim, 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 5);
    assert_eq!(player_hp(&sim), hp - 2);
}

#[test]
fn paels_eye_never_triggers_on_turn_1_with_whispering_earring() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::PaelsEye]);
    // The Earring is only looked up by presence here; add it after the opening so its autoplay stays out.
    fight(&mut sim, &[MonsterId::SingleAttackMoveMonster]);
    sts2::core::api::add_relic_silently(&mut sim.g, RelicId::WhisperingEarring);
    let hp = player_hp(&sim);
    end_turns(&mut sim, 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 0);
    assert_eq!(player_hp(&sim), hp - 1);
    assert_eq!(state(&sim, RelicId::PaelsEye)[0], 0);
}

#[test]
fn paels_legion_doubles_card_block_then_sleeps_two_turns() {
    assert!(monster_b(MonsterId::PaelsLegion).ported());
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::PaelsLegion]);
    fight(&mut sim, &[DUMMY]);
    // BeforeCombatStart summons the pet.
    let pets = sim.g.combat().pets.clone();
    assert_eq!(pets.len(), 1);
    assert_eq!(sim.g.creature(pets[0]).monster_id(), Some(MonsterId::PaelsLegion));
    play(&mut sim, DEF, None);
    assert_eq!(block(&sim, P), 10);
    assert_eq!(state(&sim, RelicId::PaelsLegion)[0], 2);
    let r = sim.g.player.relics[0].uid;
    assert_eq!(relic_b(RelicId::PaelsLegion).display_amount(&sim.g, r), Some(2));
    // On cooldown: normal block.
    play(&mut sim, DEF, None);
    assert_eq!(block(&sim, P), 15);
    end_turns(&mut sim, 1);
    assert_eq!(state(&sim, RelicId::PaelsLegion)[0], 1);
    play(&mut sim, DEF, None);
    assert_eq!(block(&sim, P), 5);
    end_turns(&mut sim, 1);
    assert_eq!(state(&sim, RelicId::PaelsLegion)[0], 0);
    play(&mut sim, DEF, None);
    assert_eq!(block(&sim, P), 10);
    assert_eq!(state(&sim, RelicId::PaelsLegion)[0], 2);
}

#[test]
fn paels_legion_does_not_double_unpowered_relic_block_and_summons_when_obtained_in_combat() {
    let mut sim = sandbox(&of(DEF, 12), &[]);
    fight(&mut sim, &[DUMMY]);
    obtain(&mut sim, RelicId::PaelsLegion);
    assert_eq!(sim.g.combat().pets.len(), 1);
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(7), ValueProp::UNPOWERED, None).map(|_| ()));
    assert_eq!(block(&sim, P), 7);
    assert_eq!(state(&sim, RelicId::PaelsLegion)[0], 0);
}

#[test]
fn paels_tooth_removes_upgradable_cards_and_returns_one_upgraded_after_each_combat() {
    let mut sim = run_with_deck("TOOTH", &[(STRIKE, 0), (DEF, 0), (BASH, 0), (STRIKE, 1), (DEF, 0), (STRIKE, 0), (DEF, 0)]);
    obtain_via_reward(&mut sim, RelicId::PaelsTooth);
    assert_eq!(kind(&sim), SelectKind::DeckForRemoval);
    let (req, _) = sim.pending_choice().unwrap();
    // Only upgradable cards are offered (the Strike+ is not), up to 5 (`Cards`).
    assert_eq!((req.max, req.option_count), (5, 6));
    for i in 0..5 {
        select(&mut sim, i);
    }
    // STRIKE, DEF, BASH, DEF, STRIKE were removed.
    assert_eq!(deck_ids(&sim), vec![STRIKE, DEF]);
    let r = sim.g.player.relics.iter().find(|r| r.id == RelicId::PaelsTooth).unwrap().uid;
    assert_eq!(relic_b(RelicId::PaelsTooth).display_amount(&sim.g, r), Some(5));
    // Stored ordered by id entry (ordinal): BASH, DEFEND_IRONCLAD x2, STRIKE_IRONCLAD x2.
    let stored: Vec<CardId> = state(&sim, RelicId::PaelsTooth).iter().take_while(|v| **v != 0).map(|v| sim.g.cards[(*v - 1) as usize].id).collect();
    assert_eq!(stored, vec![BASH, DEF, DEF, STRIKE, STRIKE]);
    skip_to_map(&mut sim);
    // After the next combat one stored card (Rewards stream) comes back upgraded.
    start_room_combat(&mut sim, EASY);
    let mut rng = sim.g.player_rngs[PStream::Rewards as usize].clone();
    let expected = rng.next_item(&stored).unwrap();
    win_combat(&mut sim);
    assert_eq!(deck_ids(&sim), vec![STRIKE, DEF, expected]);
    assert_eq!(sim.g.card(sim.g.player.deck[2]).upgrade, 1);
    assert_eq!(relic_b(RelicId::PaelsTooth).display_amount(&sim.g, r), Some(4));
}

#[test]
fn paels_wing_sacrifice_gives_a_relic_every_second_time() {
    let mut sim = new_run("WING");
    obtain(&mut sim, RelicId::PaelsWing);
    let relics = sim.g.player.relics.len();
    let deck = sim.g.player.deck.len();
    for round in 1..=2 {
        fight_to_rewards(&mut sim, EASY, vec![]);
        let idx = reward_index(&sim, |i| matches!(i, ChoiceItem::CardPack(_)));
        select(&mut sim, idx);
        assert_eq!(kind(&sim), SelectKind::CardReward);
        let alt = CardRewardAlt::Custom { owner: RelicId::PaelsWing, completes_reward: true, ends_selection: true };
        let idx = reward_index(&sim, |i| *i == ChoiceItem::CardRewardAlt(alt));
        // Skip + Sacrifice: at most 2 alternatives.
        assert_eq!(sim.pending_choice().unwrap().0.items.len(), 3 + 2);
        select(&mut sim, idx);
        // The sacrificed reward is complete: it is gone from the rewards screen.
        if sim.pending.is_some() {
            assert_eq!(kind(&sim), SelectKind::Rewards);
            assert!(!sim.pending_choice().unwrap().0.items.iter().any(|i| matches!(i, ChoiceItem::CardPack(_))));
        }
        skip_to_map(&mut sim);
        assert_eq!(state(&sim, RelicId::PaelsWing)[0], round);
        assert_eq!(sim.g.player.relics.len(), relics + (round as usize) / 2);
        assert_eq!(sim.g.player.deck.len(), deck);
    }
}

// ------------------------------------------------------------------ energy / combat relics

#[test]
fn philosophers_stone_gives_energy_and_strength_to_enemies() {
    let mut sim = sandbox(&of(DEF, 10), &[RelicId::PhilosophersStone]);
    fight(&mut sim, &[DUMMY, DUMMY]);
    assert_eq!(en(&sim), 4);
    assert_eq!(power(&sim, enemy(&sim, 0), PowerId::StrengthPower), 1);
    assert_eq!(power(&sim, enemy(&sim, 1), PowerId::StrengthPower), 1);
    assert_eq!(power(&sim, P, PowerId::StrengthPower), 0);
    // A creature summoned later gets it too.
    let added = sim.with_cx(|cx| CreatureCmd::add(cx, DUMMY, None));
    assert_eq!(power(&sim, added, PowerId::StrengthPower), 1);
}

#[test]
fn pollinous_core_draws_2_more_every_4th_turn() {
    let mut sim = sandbox(&of(DEF, 30), &[RelicId::PollinousCore]);
    fight(&mut sim, &[DUMMY]);
    let mut hands = vec![sim.g.combat().hand.len()];
    let mut seen = vec![state(&sim, RelicId::PollinousCore)[0]];
    for _ in 0..7 {
        end_turns(&mut sim, 1);
        hands.push(sim.g.combat().hand.len());
        seen.push(state(&sim, RelicId::PollinousCore)[0]);
    }
    assert_eq!(hands, vec![5, 5, 5, 7, 5, 5, 5, 7]);
    assert_eq!(seen, vec![1, 2, 3, 0, 1, 2, 3, 0]);
}

#[test]
fn prismatic_gem_gives_energy_and_opens_card_rewards_to_every_character_pool() {
    let mut sim = sandbox(&of(DEF, 10), &[RelicId::PrismaticGem]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(en(&sim), 4);

    let mut sim = new_run("GEM");
    obtain(&mut sim, RelicId::PrismaticGem);
    let all = vec![CardPoolId::IroncladCardPool, CardPoolId::SilentCardPool, CardPoolId::RegentCardPool, CardPoolId::NecrobinderCardPool, CardPoolId::DefectCardPool];
    let modify = |sim: &mut Sim, mut o: CardCreationOptions| {
        sim.with_cx(|cx| hook::modify_card_reward_creation_options(cx, &mut o));
        o
    };
    let base = CardCreationOptions::for_non_combat_with_default_odds(vec![CardPoolId::IroncladCardPool], CardFilter::Rarity(CardRarity::Rare));
    // Not a card reward: untouched.
    assert_eq!(modify(&mut sim, base.clone()).card_pools, vec![CardPoolId::IroncladCardPool]);
    // A card reward: all character pools, filter kept.
    let o = modify(&mut sim, base.clone().with_flags(CardCreationFlags::IS_CARD_REWARD));
    assert_eq!(o.card_pools, all);
    assert_eq!(o.filter, CardFilter::Rarity(CardRarity::Rare));
    // NoCardPoolModifications, custom pools and colorless-only pools are left alone.
    let o = modify(&mut sim, base.clone().with_flags(CardCreationFlags::IS_CARD_REWARD | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS));
    assert_eq!(o.card_pools, vec![CardPoolId::IroncladCardPool]);
    let o = modify(&mut sim, CardCreationOptions::for_non_combat_with_default_odds_custom(vec![BASH]).with_flags(CardCreationFlags::IS_CARD_REWARD));
    assert!(o.card_pools.is_empty() && o.custom_pool == Some(vec![BASH]));
    let o = modify(&mut sim, CardCreationOptions::for_non_combat_with_default_odds(vec![CardPoolId::ColorlessCardPool], CardFilter::None).with_flags(CardCreationFlags::IS_CARD_REWARD));
    assert_eq!(o.card_pools, vec![CardPoolId::ColorlessCardPool]);
    // A mixed list keeps its extra pools after the character pools.
    let o = modify(&mut sim, CardCreationOptions::for_non_combat_with_default_odds(vec![CardPoolId::ColorlessCardPool, CardPoolId::SilentCardPool], CardFilter::None).with_flags(CardCreationFlags::IS_CARD_REWARD));
    let mut expect = all.clone();
    expect.push(CardPoolId::ColorlessCardPool);
    assert_eq!(o.card_pools, expect);
}

// ------------------------------------------------------------------ batch 2: P-S

#[test]
fn pumpkin_candle_burns_for_5_combats_and_can_be_rekindled() {
    let mut sim = new_run("CANDLE");
    obtain(&mut sim, RelicId::PumpkinCandle);
    assert_eq!(state(&sim, RelicId::PumpkinCandle)[0], 5);
    let r = sim.g.player.relics.iter().find(|r| r.id == RelicId::PumpkinCandle).unwrap().uid;
    assert_eq!(relic_b(RelicId::PumpkinCandle).display_amount(&sim.g, r), Some(5));
    start_room_combat(&mut sim, EASY);
    assert_eq!(en(&sim), 4);
    win_combat(&mut sim);
    skip_to_map(&mut sim);
    assert_eq!(state(&sim, RelicId::PumpkinCandle)[0], 4);
    // Burnt out: no energy, and the count does not go below 0.
    set_state(&mut sim, RelicId::PumpkinCandle, 0, 0);
    start_room_combat(&mut sim, EASY);
    assert_eq!(en(&sim), 3);
    win_combat(&mut sim);
    skip_to_map(&mut sim);
    assert_eq!(state(&sim, RelicId::PumpkinCandle)[0], 0);
    // The rest site offers KINDLE, which adds 5.
    let options = sim.with_cx(|cx| run::rest::generate_options(cx));
    assert_eq!(options, vec![RestOption::Heal, RestOption::Smith { count: 1 }, RestOption::Kindle]);
    sim.with_cx(|cx| relic_b(RelicId::PumpkinCandle).on_rest_site_option(cx, r, RestOption::Kindle));
    assert_eq!(state(&sim, RelicId::PumpkinCandle)[0], 5);
}

#[test]
fn radiant_pearl_adds_a_luminesce_on_turn_1_only() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::RadiantPearl]);
    fight(&mut sim, &[DUMMY]);
    let hand = hand_ids(&sim);
    assert_eq!(hand.len(), 6);
    assert_eq!(hand[0], CardId::Luminesce);
    assert_eq!(hand.iter().filter(|c| **c == CardId::Luminesce).count(), 1);
    play(&mut sim, CardId::Luminesce, None);
    end_turns(&mut sim, 1);
    assert_eq!(hand_ids(&sim).iter().filter(|c| **c == CardId::Luminesce).count(), 0);
    assert_eq!(hand_ids(&sim).len(), 5);
}

#[test]
fn royal_poison_deals_4_unblockable_on_turn_1() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::RoyalPoison]);
    let hp = player_hp(&sim);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(damage_events(&mut sim, P), vec![(0, 4)]);
    assert_eq!(player_hp(&sim), hp - 4);
    end_turns(&mut sim, 2);
    assert_eq!(damage_events(&mut sim, P), vec![]);
    assert_eq!(player_hp(&sim), hp - 4);
    // Unblockable | Unpowered: block does not absorb it.
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::RoyalPoison, RelicId::Sai]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(damage_events(&mut sim, P), vec![(0, 4)]);
}

#[test]
fn runic_pyramid_keeps_the_hand() {
    let mut sim = sandbox(&of(DEF, 20), &[RelicId::RunicPyramid]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(hand_ids(&sim).len(), 5);
    end_turns(&mut sim, 1);
    assert_eq!(hand_ids(&sim).len(), 10);
    assert_eq!(pile_ids(&sim, PileType::Discard).len(), 0);
}

#[test]
fn sai_gives_7_unpowered_block_every_turn() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::Sai]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(block(&sim, P), 7);
    apply_power(&mut sim, P, PowerId::DexterityPower, 3);
    apply_power(&mut sim, P, PowerId::FrailPower, 3);
    end_turns(&mut sim, 1);
    assert_eq!(block(&sim, P), 7);
}

#[test]
fn sand_castle_upgrades_6_random_upgradable_cards() {
    let mut deck = of(STRIKE, 5);
    deck.extend(of(DEF, 4));
    deck.push((BASH, 1));
    let mut sim = run_with_deck("CASTLE", &deck);
    let mut niche = sim.g.rngs[Stream::Niche as usize].clone();
    let mut nine = [0u8; 9];
    niche.shuffle(&mut nine);
    obtain(&mut sim, RelicId::SandCastle);
    assert_eq!(upgraded_in_deck(&sim), 1 + 6);
    // One shuffle of the 9 upgradable cards on the Niche stream.
    assert_eq!(sim.g.rngs[Stream::Niche as usize], niche);
    // Fewer than 6 upgradable cards: all of them.
    let mut sim = run_with_deck("CASTLE2", &[(STRIKE, 0), (DEF, 0), (BASH, 1)]);
    obtain(&mut sim, RelicId::SandCastle);
    assert_eq!(upgraded_in_deck(&sim), 3);
}

#[test]
fn scroll_boxes_offers_two_bundles_of_two_commons_and_an_uncommon() {
    let mut sim = run_with_deck("SCROLL", &of(STRIKE, 5));
    assert!(relic_b(RelicId::ScrollBoxes).is_allowed_at_neow(&sim.g));
    obtain_via_reward(&mut sim, RelicId::ScrollBoxes);
    assert_eq!(kind(&sim), SelectKind::ChooseABundle);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.groups, vec![3, 3]);
    let ids: Vec<CardId> = req.cards.iter().map(|c| sim.g.card(*c).id).collect();
    let rar: Vec<CardRarity> = ids.iter().map(|c| c.def().rarity).collect();
    use CardRarity::{Common as C, Uncommon as U};
    assert_eq!(rar, vec![C, C, U, C, C, U]);
    assert!(ids.iter().all(|c| c.def().pool == Some(CardPoolId::IroncladCardPool)));
    for i in 0..6 {
        for j in 0..i {
            assert_ne!(ids[i], ids[j]);
        }
    }
    select(&mut sim, 1);
    let deck = deck_ids(&sim);
    assert_eq!(deck.len(), 8);
    assert_eq!(&deck[5..], &ids[3..]);
}

#[test]
fn scroll_boxes_bundles_use_the_rewards_stream() {
    let mut sim = run_with_deck("SCROLL2", &of(STRIKE, 5));
    let mut rng = sim.g.player_rngs[PStream::Rewards as usize].clone();
    let pool = sts2::core::factory::unlocked_cards(CardPoolId::IroncladCardPool);
    let commons: Vec<CardId> = pool.iter().copied().filter(|c| c.def().rarity == CardRarity::Common).collect();
    let uncommons: Vec<CardId> = pool.iter().copied().filter(|c| c.def().rarity == CardRarity::Uncommon).collect();
    let mut used: Vec<CardId> = Vec::new();
    let mut expect: Vec<Vec<CardId>> = Vec::new();
    for _ in 0..2 {
        let mut l: Vec<CardId> = commons.iter().copied().filter(|c| !used.contains(c)).collect();
        let mut b = Vec::new();
        for _ in 0..2 {
            let c = rng.next_item(&l).unwrap();
            l.retain(|x| *x != c);
            used.push(c);
            b.push(c);
        }
        let u = rng.next_item(&uncommons).unwrap();
        used.push(u);
        b.push(u);
        expect.push(b);
    }
    let got = sim.with_cx(|cx| sts2_content_relics::scroll_boxes::generate_random_bundles(cx));
    assert_eq!(got, expect);
    assert_eq!(sim.g.player_rngs[PStream::Rewards as usize], rng);
}

#[test]
fn sea_glass_offers_5_cards_of_each_rarity_and_adds_the_chosen_ones() {
    let mut sim = run_with_deck("GLASS", &of(STRIKE, 5));
    obtain_via_reward(&mut sim, RelicId::SeaGlass);
    assert_eq!(kind(&sim), SelectKind::SimpleGridForRewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max, req.option_count), (0, 15, 15));
    let ids: Vec<CardId> = req.cards.iter().map(|c| sim.g.card(*c).id).collect();
    use CardRarity::{Common as C, Rare as Ra, Uncommon as U};
    assert_eq!(ids.iter().map(|c| c.def().rarity).collect::<Vec<_>>(), vec![C, C, C, C, C, U, U, U, U, U, Ra, Ra, Ra, Ra, Ra]);
    // No character assigned: defaults to Ironclad (slot 0 holds CharacterId + 1).
    assert!(ids.iter().all(|c| c.def().pool == Some(CardPoolId::IroncladCardPool)));
    assert_eq!(state(&sim, RelicId::SeaGlass)[0], CharacterId::Ironclad as i32 + 1);
    select(&mut sim, 0);
    select(&mut sim, 12);
    sim.step(Action::Confirm);
    let deck = deck_ids(&sim);
    assert_eq!(deck.len(), 7);
    assert_eq!(&deck[5..], &[ids[0], ids[12]]);
}

#[test]
fn seal_of_gold_trades_5_gold_for_1_energy_each_turn() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::SealOfGold]);
    sim.g.player.gold = 12;
    fight(&mut sim, &[DUMMY]);
    assert_eq!((en(&sim), sim.g.player.gold), (4, 7));
    end_turns(&mut sim, 1);
    assert_eq!((en(&sim), sim.g.player.gold), (4, 2));
    end_turns(&mut sim, 1);
    assert_eq!((en(&sim), sim.g.player.gold), (3, 2));
}

#[test]
fn sere_talon_adds_2_curses_and_3_wishes() {
    let mut sim = run_with_deck("TALON", &of(STRIKE, 5));
    let mut niche = sim.g.rngs[Stream::Niche as usize].clone();
    // Clumsy, Debt, Decay, Doubt, Guilty, Injury, Normality, Regret, Shame, Writhe in id order.
    let mut avail = vec![CardId::Clumsy, CardId::Debt, CardId::Decay, CardId::Doubt, CardId::Guilty, CardId::Injury, CardId::Normality, CardId::Regret, CardId::Shame, CardId::Writhe];
    let a = niche.next_item(&avail).unwrap();
    avail.retain(|c| *c != a);
    let b = niche.next_item(&avail).unwrap();
    obtain(&mut sim, RelicId::SereTalon);
    let deck = deck_ids(&sim);
    assert_eq!(&deck[5..], &[a, b, CardId::Wish, CardId::Wish, CardId::Wish]);
    assert_eq!(sim.g.rngs[Stream::Niche as usize], niche);
}

#[test]
fn signet_ring_gives_999_gold() {
    let mut sim = new_run("SIGNET");
    let gold = sim.g.player.gold;
    obtain(&mut sim, RelicId::SignetRing);
    assert_eq!(sim.g.player.gold, gold + 999);
}

fn open_card_reward(sim: &mut Sim) -> Vec<CardUid> {
    let idx = reward_index(sim, |i| matches!(i, ChoiceItem::CardPack(_)));
    let (req, _) = sim.pending_choice().unwrap();
    match &req.items[idx as usize] {
        ChoiceItem::CardPack(c) => c.clone(),
        _ => unreachable!(),
    }
}

#[test]
fn silken_tress_takes_all_gold_and_glams_the_next_card_reward_only() {
    let mut sim = new_run("TRESS");
    assert!(sim.g.player.gold > 0);
    obtain(&mut sim, RelicId::SilkenTress);
    assert_eq!(sim.g.player.gold, 0);
    let r = sim.g.player.relics.iter().find(|r| r.id == RelicId::SilkenTress).unwrap().uid;
    assert!(!relic_b(RelicId::SilkenTress).is_used_up(&sim.g, r));
    fight_to_rewards(&mut sim, EASY, vec![]);
    let cards = open_card_reward(&mut sim);
    assert_eq!(cards.len(), 3);
    for c in &cards {
        let e = sim.g.card(*c).enchant.as_ref().expect("Glam");
        assert_eq!((e.id, e.amount), (EnchantmentId::Glam, 1));
    }
    assert!(relic_b(RelicId::SilkenTress).is_used_up(&sim.g, r));
    skip_to_map(&mut sim);
    fight_to_rewards(&mut sim, EASY, vec![]);
    let cards = open_card_reward(&mut sim);
    assert!(cards.iter().all(|c| sim.g.card(*c).enchant.is_none()));
}

#[test]
fn silver_crucible_upgrades_the_first_3_card_rewards_and_skips_the_first_chest() {
    let mut sim = new_run("CRUCIBLE");
    obtain(&mut sim, RelicId::SilverCrucible);
    assert!(relic_b(RelicId::SilverCrucible).is_allowed(&sim.g));
    let r = sim.g.player.relics.iter().find(|r| r.id == RelicId::SilverCrucible).unwrap().uid;
    for n in 1..=3 {
        fight_to_rewards(&mut sim, EASY, vec![]);
        let cards = open_card_reward(&mut sim);
        assert!(cards.iter().all(|c| sim.g.card(*c).upgrade == 1), "reward {n}");
        assert_eq!(state(&sim, RelicId::SilverCrucible)[0], n);
        assert_eq!(relic_b(RelicId::SilverCrucible).display_amount(&sim.g, r), if n < 3 { Some(3 - n) } else { None });
        skip_to_map(&mut sim);
    }
    fight_to_rewards(&mut sim, EASY, vec![]);
    let cards = open_card_reward(&mut sim);
    assert!(cards.iter().all(|c| sim.g.card(*c).upgrade == 0));
    assert_eq!(state(&sim, RelicId::SilverCrucible)[0], 3);
    skip_to_map(&mut sim);
    // Not used up until a treasure room has been entered.
    assert!(!relic_b(RelicId::SilverCrucible).is_used_up(&sim.g, r));
    // First chest: no relic, no gold.
    let gold = sim.g.player.gold;
    let relics = sim.g.player.relics.len();
    sim.with_cx(|cx| run::treasure::visit(cx));
    assert_eq!((sim.g.player.gold, sim.g.player.relics.len()), (gold, relics));
    assert_eq!(state(&sim, RelicId::SilverCrucible)[1], 1);
    assert!(!hook::should_generate_treasure(&sim.g));
    assert!(relic_b(RelicId::SilverCrucible).is_used_up(&sim.g, r));
    // From the second chest on, treasure is generated again.
    sim.with_cx(|cx| hook::after_room_entered(cx, &run::room_info_for(RoomType::Treasure)));
    assert_eq!(state(&sim, RelicId::SilverCrucible)[1], 2);
    assert!(hook::should_generate_treasure(&sim.g));
}

#[test]
fn small_capsule_offers_a_random_relic() {
    let mut sim = new_run("CAPSULE");
    let relics = sim.g.player.relics.len();
    obtain_via_reward(&mut sim, RelicId::SmallCapsule);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items.len(), 1);
    let ChoiceItem::Relic(r) = req.items[0] else { panic!("not a relic") };
    select(&mut sim, 0);
    assert!(has(&sim, r));
    assert!(sim.g.player.relics.len() >= relics + 2);
}

#[test]
fn snecko_eye_confuses_and_draws_2_more() {
    let mut sim = sandbox(&of(DEF, 20), &[RelicId::SneckoEye]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(hand_ids(&sim).len(), 7);
    assert_eq!(power(&sim, P, PowerId::ConfusedPower), 1);
    end_turns(&mut sim, 1);
    assert_eq!(hand_ids(&sim).len(), 7);
    // Obtained mid-combat it applies immediately; outside combat it does nothing.
    let mut sim = sandbox(&of(DEF, 20), &[]);
    obtain(&mut sim, RelicId::SneckoEye);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power(&sim, P, PowerId::ConfusedPower), 1);
    let mut sim = sandbox(&of(DEF, 20), &[]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power(&sim, P, PowerId::ConfusedPower), 0);
    obtain(&mut sim, RelicId::SneckoEye);
    assert_eq!(power(&sim, P, PowerId::ConfusedPower), 1);
}

#[test]
fn sozu_gives_energy_and_blocks_potions() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::Sozu]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(en(&sim), 4);
    let got = sim.with_cx(|cx| sts2::core::potion::try_to_procure(cx, PotionId::BlockPotion));
    assert!(!got);
    assert_eq!(sim.g.player.potions.iter().flatten().count(), 0);
}

#[test]
fn spiked_gauntlets_give_energy_and_make_powers_cost_1_more() {
    let mut deck = of(CardId::Inflame, 2);
    deck.extend(of(STRIKE, 3));
    let mut sim = sandbox(&deck, &[RelicId::SpikedGauntlets]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(en(&sim), 4);
    play(&mut sim, CardId::Inflame, None);
    assert_eq!(en(&sim), 2);
    let t = e0(&sim);
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(en(&sim), 1);
}
