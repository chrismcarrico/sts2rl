//! Package `relics-event-b`: Ancient / Event relics N-Z (Neow's, Pael's, Orobas', Tanx's, Vakuu's ...).
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::exec::ChoiceItem;
use sts2::core::prelude::{card, hook, run, CardCmd, CardPileCmd, CreatureCmd, Dec, RelicCmd, RestOption, Reward};
use sts2::core::registry::{card_b, monster_b, relic_b};
use sts2::core::run::types::{AfterCombat, CardCreationFlags, CardCreationOptions, CardFilter, CardRewardAlt};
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
    sim.g.combat().pcs[0].energy
}

fn state(sim: &Sim, id: RelicId) -> [i32; 6] {
    sim.g.players[0].relics.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no {id:?}")).state
}

fn set_state(sim: &mut Sim, id: RelicId, slot: usize, v: i32) {
    sim.g.players[0].relics.iter_mut().find(|r| r.id == id).unwrap().state[slot] = v;
}

fn has(sim: &Sim, id: RelicId) -> bool {
    sim.g.players[0].relics.iter().any(|r| r.id == id)
}

fn deck_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).id).collect()
}

fn deck_count(sim: &Sim, id: CardId) -> usize {
    deck_ids(sim).iter().filter(|c| **c == id).count()
}

fn upgraded_in_deck(sim: &Sim) -> usize {
    sim.g.players[0].deck.iter().filter(|c| sim.g.card(**c).is_upgraded()).count()
}

fn enchanted_in_deck(sim: &Sim, e: EnchantmentId) -> Vec<(CardId, i32)> {
    sim.g.players[0].deck.iter().filter_map(|c| sim.g.card(*c).enchant.as_ref().filter(|x| x.id == e).map(|x| (sim.g.card(*c).id, x.amount))).collect()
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
    let old = sim.g.players[0].deck.clone();
    sim.with_cx(|cx| CardPileCmd::remove_from_deck(cx, &old));
    for &(id, up) in cards {
        let c = run::create_card(&mut sim.g, PlayerId::P0, id);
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
    sim.with_cx(|cx| RelicCmd::obtain(cx, PlayerId::P0, id).map(|_| ()));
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
    sim.g.run_mut().extra_rewards.extend(extra.into_iter().map(|r| (sts2::core::state::PlayerId::P0, r)));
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
    let ups: Vec<u8> = sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
    assert_eq!(ups, vec![0, 1, 0, 1, 0]);
}

#[test]
fn neows_torment_adds_neows_fury() {
    let mut sim = new_run("TORMENT");
    let n = sim.g.players[0].deck.len();
    obtain(&mut sim, RelicId::NeowsTorment);
    assert_eq!(sim.g.players[0].deck.len(), n + 1);
    assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).id, CardId::NeowsFury);
}

#[test]
fn neows_bones_offers_two_neow_relics_then_adds_a_curse() {
    let mut sim = run_with_deck("BONES", &of(STRIKE, 5));
    obtain_via_reward(&mut sim, RelicId::NeowsBones);
    // The pickup opens its own rewards screen with exactly 2 (`Relics`) Neow relics, which cannot be skipped.
    assert_eq!(kind(&sim), SelectKind::Rewards);
    assert!(!sim.legal_actions().contains(&Action::Skip));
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
    let bash = sim.g.players[0].deck[2];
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
    assert!(sim.g.card(sim.g.players[0].deck[1]).enchant.is_none());
    // Twin Strike has the Strike tag but is not Basic.
    assert!(sim.g.card(sim.g.players[0].deck[3]).enchant.is_none());
}

#[test]
fn pomander_upgrades_one_chosen_card() {
    let mut sim = run_with_deck("POMANDER", &[(STRIKE, 0), (DEF, 0), (BASH, 0)]);
    obtain_via_reward(&mut sim, RelicId::Pomander);
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    assert_eq!(sim.pending_choice().unwrap().0.max, 1);
    pick_card(&mut sim, BASH);
    let ups: Vec<u8> = sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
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
            let options = sts2::core::factory::default_transformation_options(&sim.g, sim.g.players[0].deck[*i], false);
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
    let slots = sim.g.players[0].potions.len();
    let had = sim.g.players[0].potions.iter().flatten().count();
    let mut rng = sim.g.rngs[Stream::CombatPotionGeneration as usize].clone();
    let expected = run::relic_bag::create_random_potions(run::relic_bag::potion_options(&sim.g, PlayerId::P0, &[]), 2, &mut rng);
    obtain(&mut sim, RelicId::PhialHolster);
    assert_eq!(sim.g.players[0].potions.len(), slots + 1);
    let got: Vec<PotionId> = sim.g.players[0].potions.iter().flatten().map(|p| p.id).collect();
    assert_eq!(got.len(), had + 2);
    assert_eq!(&got[had..], &[expected[0].unwrap(), expected[1].unwrap()]);
    assert_eq!(sim.g.rngs[Stream::CombatPotionGeneration as usize], rng);
}

// ------------------------------------------------------------------ Pael's relics

#[test]
fn paels_blood_draws_one_more_card_every_turn() {
    let mut sim = sandbox(&of(STRIKE, 14), &[RelicId::PaelsBlood]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 6);
    end_turns(&mut sim, 1);
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 6);
}

#[test]
fn paels_claw_enchants_every_enchantable_card_with_goopy() {
    let mut sim = run_with_deck("CLAW", &[(STRIKE, 0), (DEF, 0), (BASH, 0), (DEF, 1), (CardId::Clumsy, 0)]);
    obtain(&mut sim, RelicId::PaelsClaw);
    let expected: Vec<(CardId, i32)> = sim
        .g
        .players[0]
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
    let r = sim.g.players[0].relics[0].uid;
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
    let options = sim.with_cx(|cx| run::rest::generate_options(cx, PlayerId::P0));
    assert_eq!(options, vec![RestOption::Heal, RestOption::Smith { count: 1 }, RestOption::Clone]);
}

#[test]
fn paels_horn_adds_two_relax() {
    let mut sim = new_run("HORN");
    let n = sim.g.players[0].deck.len();
    obtain(&mut sim, RelicId::PaelsHorn);
    assert_eq!(sim.g.players[0].deck.len(), n + 2);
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
    sts2::core::api::add_relic_silently(&mut sim.g, PlayerId::P0, RelicId::WhisperingEarring);
    let hp = player_hp(&sim);
    end_turns(&mut sim, 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 0);
    assert_eq!(player_hp(&sim), hp - 1);
    assert_eq!(state(&sim, RelicId::PaelsEye)[0], 0);
}

#[test]
fn paels_legion_doubles_card_block_then_sleeps_two_turns() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::PaelsLegion]);
    assert!(monster_b(MonsterId::PaelsLegion).ported());
    fight(&mut sim, &[DUMMY]);
    // BeforeCombatStart summons the pet.
    let pets = sim.g.combat().pcs[0].pets.clone();
    assert_eq!(pets.len(), 1);
    assert_eq!(sim.g.creature(pets[0]).monster_id(), Some(MonsterId::PaelsLegion));
    play(&mut sim, DEF, None);
    assert_eq!(block(&sim, P), 10);
    assert_eq!(state(&sim, RelicId::PaelsLegion)[0], 2);
    let r = sim.g.players[0].relics[0].uid;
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
    assert_eq!(sim.g.combat().pcs[0].pets.len(), 1);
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
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::PaelsTooth).unwrap().uid;
    assert_eq!(relic_b(RelicId::PaelsTooth).display_amount(&sim.g, r), Some(5));
    // Stored ordered by id entry (ordinal): BASH, DEFEND_IRONCLAD x2, STRIKE_IRONCLAD x2.
    let stored: Vec<CardId> = state(&sim, RelicId::PaelsTooth).iter().take_while(|v| **v != 0).map(|v| sim.g.cards[(*v - 1) as usize].id).collect();
    assert_eq!(stored, vec![BASH, DEF, DEF, STRIKE, STRIKE]);
    skip_to_map(&mut sim);
    // After the next combat one stored card (Rewards stream) comes back upgraded.
    start_room_combat(&mut sim, EASY);
    let mut rng = sim.g.players[0].rngs[PStream::Rewards as usize].clone();
    let expected = rng.next_item(&stored).unwrap();
    win_combat(&mut sim);
    assert_eq!(deck_ids(&sim), vec![STRIKE, DEF, expected]);
    assert_eq!(sim.g.card(sim.g.players[0].deck[2]).upgrade, 1);
    assert_eq!(relic_b(RelicId::PaelsTooth).display_amount(&sim.g, r), Some(4));
}

#[test]
fn paels_wing_sacrifice_gives_a_relic_every_second_time() {
    let mut sim = new_run("WING");
    obtain(&mut sim, RelicId::PaelsWing);
    let relics = sim.g.players[0].relics.len();
    let deck = sim.g.players[0].deck.len();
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
        assert_eq!(sim.g.players[0].relics.len(), relics + (round as usize) / 2);
        assert_eq!(sim.g.players[0].deck.len(), deck);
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
    let mut hands = vec![sim.g.combat().pcs[0].hand.len()];
    let mut seen = vec![state(&sim, RelicId::PollinousCore)[0]];
    for _ in 0..7 {
        end_turns(&mut sim, 1);
        hands.push(sim.g.combat().pcs[0].hand.len());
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
        sim.with_cx(|cx| hook::modify_card_reward_creation_options(cx, PlayerId::P0, &mut o));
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
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::PumpkinCandle).unwrap().uid;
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
    let options = sim.with_cx(|cx| run::rest::generate_options(cx, PlayerId::P0));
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
    let mut rng = sim.g.players[0].rngs[PStream::Rewards as usize].clone();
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
    let got = sim.with_cx(|cx| sts2_content_relics::scroll_boxes::generate_random_bundles(cx, PlayerId::P0));
    assert_eq!(got, expect);
    assert_eq!(sim.g.players[0].rngs[PStream::Rewards as usize], rng);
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
    sim.g.players[0].gold = 12;
    fight(&mut sim, &[DUMMY]);
    assert_eq!((en(&sim), sim.g.players[0].gold), (4, 7));
    end_turns(&mut sim, 1);
    assert_eq!((en(&sim), sim.g.players[0].gold), (4, 2));
    end_turns(&mut sim, 1);
    assert_eq!((en(&sim), sim.g.players[0].gold), (3, 2));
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
    let gold = sim.g.players[0].gold;
    obtain(&mut sim, RelicId::SignetRing);
    assert_eq!(sim.g.players[0].gold, gold + 999);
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
    assert!(sim.g.players[0].gold > 0);
    obtain(&mut sim, RelicId::SilkenTress);
    assert_eq!(sim.g.players[0].gold, 0);
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::SilkenTress).unwrap().uid;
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
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::SilverCrucible).unwrap().uid;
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
    let gold = sim.g.players[0].gold;
    let relics = sim.g.players[0].relics.len();
    sim.with_cx(|cx| run::treasure::visit(cx));
    assert_eq!((sim.g.players[0].gold, sim.g.players[0].relics.len()), (gold, relics));
    assert_eq!(state(&sim, RelicId::SilverCrucible)[1], 1);
    assert!(!hook::should_generate_treasure(&sim.g, PlayerId::P0));
    assert!(relic_b(RelicId::SilverCrucible).is_used_up(&sim.g, r));
    // From the second chest on, treasure is generated again.
    sim.with_cx(|cx| hook::after_room_entered(cx, &run::room_info_for(RoomType::Treasure)));
    assert_eq!(state(&sim, RelicId::SilverCrucible)[1], 2);
    assert!(hook::should_generate_treasure(&sim.g, PlayerId::P0));
}

#[test]
fn small_capsule_offers_a_random_relic() {
    let mut sim = new_run("CAPSULE");
    let relics = sim.g.players[0].relics.len();
    obtain_via_reward(&mut sim, RelicId::SmallCapsule);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items.len(), 1);
    let ChoiceItem::Relic(r) = req.items[0] else { panic!("not a relic") };
    select(&mut sim, 0);
    assert!(has(&sim, r));
    assert!(sim.g.players[0].relics.len() >= relics + 2);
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
    let got = sim.with_cx(|cx| sts2::core::potion::try_to_procure(cx, PlayerId::P0, PotionId::BlockPotion));
    assert!(!got);
    assert_eq!(sim.g.players[0].potions.iter().flatten().count(), 0);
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

// ------------------------------------------------------------------ batch 3: S-Y

const ELITE: EncounterId = EncounterId::BygoneEffigyElite;

#[test]
fn stone_humidifier_gives_5_max_hp_on_rest_site_heal() {
    let mut sim = new_run("HUMID");
    obtain(&mut sim, RelicId::StoneHumidifier);
    sim.g.creature_mut(P).hp = 10;
    let max = sim.g.creature(P).max_hp;
    sim.with_cx(|cx| run::rest::execute_rest_site_heal(cx, PlayerId::P0, false));
    assert_eq!(sim.g.creature(P).max_hp, max + 5);
    // 30% of the old max HP healed, then +5 from the max HP gain.
    assert_eq!(sim.g.creature(P).hp, 10 + max * 3 / 10 + 5);
}

#[test]
fn storybook_and_tanxs_whistle_add_their_cards() {
    let mut sim = new_run("BOOK");
    let n = sim.g.players[0].deck.len();
    obtain(&mut sim, RelicId::Storybook);
    assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).id, CardId::BrightestFlame);
    obtain(&mut sim, RelicId::TanxsWhistle);
    assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).id, CardId::Whistle);
    assert_eq!(sim.g.players[0].deck.len(), n + 2);
}

#[test]
fn sword_of_jade_gives_3_strength_each_combat() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::SwordOfJade]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power(&sim, P, PowerId::StrengthPower), 3);
}

#[test]
fn sword_of_stone_becomes_sword_of_jade_after_5_elites() {
    let mut sim = new_run("STONE");
    obtain(&mut sim, RelicId::SwordOfStone);
    obtain(&mut sim, RelicId::SignetRing);
    let idx = sim.g.players[0].relics.iter().position(|r| r.id == RelicId::SwordOfStone).unwrap();
    // A normal combat does not count.
    fight_to_rewards(&mut sim, EASY, vec![]);
    skip_to_map(&mut sim);
    assert_eq!(state(&sim, RelicId::SwordOfStone)[0], 0);
    set_state(&mut sim, RelicId::SwordOfStone, 0, 3);
    fight_to_rewards(&mut sim, ELITE, vec![]);
    skip_to_map(&mut sim);
    assert_eq!(state(&sim, RelicId::SwordOfStone)[0], 4);
    fight_to_rewards(&mut sim, ELITE, vec![]);
    skip_to_map(&mut sim);
    assert!(!has(&sim, RelicId::SwordOfStone));
    // Replaced in place.
    assert_eq!(sim.g.players[0].relics[idx].id, RelicId::SwordOfJade);
}

#[test]
fn tea_of_discourtesy_adds_2_dazed_to_the_draw_pile_in_the_next_combat_only() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::TeaOfDiscourtesy]);
    let r = sim.g.players[0].relics[0].uid;
    assert!(!relic_b(RelicId::TeaOfDiscourtesy).is_used_up(&sim.g, r));
    fight(&mut sim, &[DUMMY]);
    let dazed = |sim: &Sim| hand_ids(sim).iter().chain(pile_ids(sim, PileType::Draw).iter()).filter(|c| **c == CardId::Dazed).count();
    assert_eq!(dazed(&sim), 2);
    assert_eq!(hand_ids(&sim).len() + pile_ids(&sim, PileType::Draw).len(), 14);
    assert!(relic_b(RelicId::TeaOfDiscourtesy).is_used_up(&sim.g, r));
    sim.end_combat();
    fight(&mut sim, &[DUMMY]);
    assert_eq!(dazed(&sim), 0);
}

#[test]
fn the_boot_raises_small_powered_attack_damage_to_5() {
    let mut sim = sandbox(&of(STRIKE, 12), &[RelicId::TheBoot]);
    fight(&mut sim, &[DUMMY]);
    let t = e0(&sim);
    sim.drain_events();
    // 6 damage: unchanged.
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(damage_events(&mut sim, t), vec![(0, 6)]);
    // Weak: 6 * 0.75 = 4.5 -> below the minimum -> 5.
    apply_power(&mut sim, P, PowerId::WeakPower, 3);
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(damage_events(&mut sim, t), vec![(0, 5)]);
    // Fully blocked (less than 1 HP lost): not raised.
    sim.g.creature_mut(t).block = 10;
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(damage_events(&mut sim, t), vec![(4, 0)]);
    // Partly blocked: the HP loss (1) is raised to 5.
    sim.g.creature_mut(t).block = 3;
    end_turns(&mut sim, 1);
    sim.g.creature_mut(t).block = 3;
    sim.drain_events();
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(damage_events(&mut sim, t), vec![(3, 5)]);
    // Unpowered damage is not raised.
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, t, Dec::from_i32(2), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert_eq!(damage_events(&mut sim, t), vec![(0, 2)]);
}

#[test]
fn throwing_axe_plays_the_first_card_of_each_combat_twice() {
    let mut sim = sandbox(&of(STRIKE, 12), &[RelicId::ThrowingAxe]);
    fight(&mut sim, &[DUMMY]);
    let t = e0(&sim);
    sim.drain_events();
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(damage_events(&mut sim, t), vec![(0, 6), (0, 6)]);
    assert_eq!(state(&sim, RelicId::ThrowingAxe)[0], 1);
    assert_eq!(en(&sim), 2);
    play(&mut sim, STRIKE, Some(t));
    assert_eq!(damage_events(&mut sim, t), vec![(0, 6)]);
    // Reset when the next combat room is entered.
    sim.end_combat();
    fight(&mut sim, &[DUMMY]);
    assert_eq!(state(&sim, RelicId::ThrowingAxe)[0], 0);
}

#[test]
fn toasty_mittens_exhausts_the_top_card_and_gives_1_strength_each_turn() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::ToastyMittens]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 1);
    assert_eq!(power(&sim, P, PowerId::StrengthPower), 1);
    assert_eq!(hand_ids(&sim).len(), 5);
    assert_eq!(pile_ids(&sim, PileType::Draw).len(), 6);
    end_turns(&mut sim, 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 2);
    assert_eq!(power(&sim, P, PowerId::StrengthPower), 2);
    assert_eq!(pile_ids(&sim, PileType::Draw).len(), 0);
    // Empty draw pile: it reshuffles first, then exhausts.
    end_turns(&mut sim, 1);
    assert_eq!(pile_ids(&sim, PileType::Exhaust).len(), 3);
    assert_eq!(power(&sim, P, PowerId::StrengthPower), 3);
    assert_eq!(pile_ids(&sim, PileType::Draw).len(), 10 - 1 - 5);
}

#[test]
fn toasty_mittens_spares_innate_cards_on_turn_1() {
    // Innate cards sit on top of the draw pile at the first hand draw.
    let mut deck = of(DEF, 8);
    deck.push((CardId::Backstab, 0));
    assert!(CardId::Backstab.def().keywords.contains(Keywords::INNATE));
    let mut sim = sandbox(&deck, &[RelicId::ToastyMittens]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(pile_ids(&sim, PileType::Exhaust), vec![DEF]);
    assert!(hand_ids(&sim).contains(&CardId::Backstab));
}

#[test]
fn touch_of_orobas_upgrades_the_starter_relic_in_place() {
    for (ch, from, to) in [
        (CharacterId::Ironclad, RelicId::BurningBlood, RelicId::BlackBlood),
        (CharacterId::Silent, RelicId::RingOfTheSnake, RelicId::RingOfTheDrake),
        (CharacterId::Regent, RelicId::DivineRight, RelicId::DivineDestiny),
        (CharacterId::Necrobinder, RelicId::BoundPhylactery, RelicId::PhylacteryUnbound),
        (CharacterId::Defect, RelicId::CrackedCore, RelicId::InfusedCore),
    ] {
        let mut sim = run_as("OROBAS", ch);
        let idx = sim.g.players[0].relics.iter().position(|r| r.id == from).unwrap();
        assert_eq!(idx, 0);
        obtain(&mut sim, RelicId::TouchOfOrobas);
        assert!(!has(&sim, from));
        assert_eq!(sim.g.players[0].relics[idx].id, to);
        assert!(has(&sim, RelicId::TouchOfOrobas));
    }
}

#[test]
fn toy_box_offers_4_relics_and_melts_a_wax_relic_every_3_combats() {
    let mut sim = new_run("TOYBOX");
    obtain_via_reward(&mut sim, RelicId::ToyBox);
    assert_eq!(kind(&sim), SelectKind::Rewards);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.items.len(), 4);
    assert!(req.items.iter().all(|i| matches!(i, ChoiceItem::Relic(_))));
    // The relics it hands out are wax.
    let ChoiceItem::Relic(first) = req.items[0].clone() else { unreachable!() };
    select(&mut sim, 0);
    assert!(sim.g.players[0].relics.iter().find(|r| r.id == first).unwrap().is_wax);
    let mut guard = 0;
    while sim.context() != Context::Map {
        let a = if sim.legal_actions().contains(&Action::Skip) { Action::Skip } else { sim.legal_actions()[0] };
        sim.step(a);
        guard += 1;
        assert!(guard < 50);
    }
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::ToyBox).unwrap().uid;
    // The melting half works on relics flagged as wax (the flag itself cannot be set through a reward yet).
    obtain(&mut sim, RelicId::SignetRing);
    sim.g.players[0].relics.iter_mut().find(|r| r.id == RelicId::SignetRing).unwrap().is_wax = true;
    set_state(&mut sim, RelicId::ToyBox, 0, 1);
    fight_to_rewards(&mut sim, EASY, vec![]);
    skip_to_map(&mut sim);
    assert_eq!(relic_b(RelicId::ToyBox).display_amount(&sim.g, r), Some(2));
    assert_eq!(sim.g.players[0].relics.iter().filter(|r| r.is_melted).count(), 0);
    fight_to_rewards(&mut sim, EASY, vec![]);
    skip_to_map(&mut sim);
    assert_eq!(state(&sim, RelicId::ToyBox)[0], 3);
    // Exactly one wax relic melts (the one taken from the box comes first).
    assert_eq!(sim.g.players[0].relics.iter().filter(|r| r.is_wax && r.is_melted).count(), 1);
    // Used up after Combats (3) * Relics (4) combats.
    assert!(!relic_b(RelicId::ToyBox).is_used_up(&sim.g, r));
    set_state(&mut sim, RelicId::ToyBox, 0, 12);
    assert!(relic_b(RelicId::ToyBox).is_used_up(&sim.g, r));
    assert_eq!(relic_b(RelicId::ToyBox).display_amount(&sim.g, r), None);
}

#[test]
fn tri_boomerang_enchants_3_chosen_cards_with_instinct() {
    let mut sim = run_with_deck("BOOMERANG", &[(STRIKE, 0), (STRIKE, 0), (DEF, 0), (BASH, 0), (STRIKE, 0), (STRIKE, 0)]);
    obtain_via_reward(&mut sim, RelicId::TriBoomerang);
    assert_eq!(kind(&sim), SelectKind::DeckForEnchantment);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (3, 3));
    let options: Vec<CardUid> = req.cards.clone();
    assert!(options.iter().all(|c| CardCmd::can_enchant(&sim.g, EnchantmentId::Instinct, *c)));
    let picked: Vec<CardId> = options[..3].iter().map(|c| sim.g.card(*c).id).collect();
    select(&mut sim, 0);
    select(&mut sim, 1);
    select(&mut sim, 2);
    let got = enchanted_in_deck(&sim, EnchantmentId::Instinct);
    assert_eq!(got, picked.into_iter().map(|c| (c, 1)).collect::<Vec<_>>());
}

#[test]
fn velvet_choker_gives_energy_and_stops_plays_after_6_cards() {
    let mut sim = sandbox(&of(STRIKE, 20), &[RelicId::VelvetChoker, RelicId::RunicPyramid]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(en(&sim), 4);
    let r = sim.g.players[0].relics[0].uid;
    let t = e0(&sim);
    // Two turns' worth of cards in hand (Runic Pyramid), plenty of energy.
    end_turns(&mut sim, 1);
    sim.g.combat_mut().pcs[0].energy = 20;
    for n in 1..=6 {
        play(&mut sim, STRIKE, Some(t));
        assert_eq!(relic_b(RelicId::VelvetChoker).display_amount(&sim.g, r), Some(n));
    }
    assert!(!sim.g.combat().pcs[0].hand.is_empty());
    assert!(!sim.legal_actions().iter().any(|a| matches!(a, Action::PlayCard { .. })));
    let c = sim.g.combat().pcs[0].hand[0];
    assert!(!card::can_play(&sim.g, c));
    // The count resets at the start of the player's turn.
    end_turns(&mut sim, 1);
    assert_eq!(state(&sim, RelicId::VelvetChoker)[0], 0);
    assert!(sim.legal_actions().iter().any(|a| matches!(a, Action::PlayCard { .. })));
}

#[test]
fn very_hot_cocoa_gives_4_energy_on_turn_1() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::VeryHotCocoa]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(en(&sim), 7);
    end_turns(&mut sim, 1);
    assert_eq!(en(&sim), 3);
}

#[test]
fn war_hammer_upgrades_4_cards_after_an_elite() {
    let mut deck = of(STRIKE, 4);
    deck.extend(of(DEF, 4));
    let mut sim = run_with_deck("HAMMER", &deck);
    obtain(&mut sim, RelicId::WarHammer);
    fight_to_rewards(&mut sim, EASY, vec![]);
    skip_to_map(&mut sim);
    assert_eq!(upgraded_in_deck(&sim), 0);
    start_room_combat(&mut sim, ELITE);
    let mut niche = sim.g.rngs[Stream::Niche as usize].clone();
    let mut eight = [0u8; 8];
    niche.shuffle(&mut eight);
    win_combat(&mut sim);
    assert_eq!(upgraded_in_deck(&sim), 4);
    assert_eq!(sim.g.rngs[Stream::Niche as usize], niche);
}

#[test]
fn whispering_earring_gives_energy_and_plays_the_first_turn_automatically() {
    let mut sim = sandbox(&of(STRIKE, 5), &[RelicId::WhisperingEarring]);
    fight(&mut sim, &[DUMMY]);
    let t = e0(&sim);
    // 4 energy: the four leftmost Strikes are played at the first hittable enemy.
    assert_eq!(damage_events(&mut sim, t), vec![(0, 6); 4]);
    assert_eq!(en(&sim), 0);
    assert_eq!(hand_ids(&sim).len(), 1);
    assert_eq!(pile_ids(&sim, PileType::Discard).len(), 4);
    // The plays are auto-plays.
    assert!(sim.g.card_plays_finished().all(|(_, p)| p.is_auto_play));
    assert_eq!(sim.g.card_plays_finished().count(), 4);
    // Turn 2 is the player's own.
    end_turns(&mut sim, 1);
    assert_eq!(en(&sim), 4);
    assert_eq!(hand_ids(&sim).len(), 5);
    assert_eq!(damage_events(&mut sim, t), vec![]);
}

#[test]
fn whispering_earring_stops_at_13_cards() {
    // Zero-cost cards that draw keep the hand stocked: only 13 are played.
    let mut sim = sandbox(&of(CardId::FlashOfSteel, 30), &[RelicId::WhisperingEarring]);
    assert!(card_b(CardId::FlashOfSteel).ported());
    assert_eq!(CardId::FlashOfSteel.def().cost, 0);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(sim.g.card_plays_finished().count(), 13);
    assert_eq!(en(&sim), 4);
}

/// Resolves whatever room the last travel entered, until the map is shown again.
fn finish_room(sim: &mut Sim) {
    let mut guard = 0;
    while sim.context() != Context::Map {
        if sim.pending.is_none() && sim.in_combat() {
            win_combat(sim);
        } else if sim.legal_actions().contains(&Action::Skip) {
            sim.step(Action::Skip);
        } else {
            let a = sim.legal_actions()[0];
            sim.step(a);
        }
        guard += 1;
        assert!(guard < 500, "stuck in {:?}", sim.context());
    }
}

fn travels(sim: &mut Sim) -> Vec<(i8, i8)> {
    sim.legal_actions().iter().filter_map(|a| match a {
        Action::Travel { col, row } => Some((*col, *row)),
        _ => None,
    }).collect()
}

#[test]
fn winged_boots_allow_3_free_travels() {
    let mut sim = new_run("BOOTS");
    assert!(relic_b(RelicId::WingedBoots).is_allowed(&sim.g));
    let normal_first = travels(&mut sim);
    obtain(&mut sim, RelicId::WingedBoots);
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::WingedBoots).unwrap().uid;
    // Free travel: every point of the next row is reachable.
    let free_first = travels(&mut sim);
    assert!(free_first.len() >= normal_first.len());
    assert!(normal_first.iter().all(|c| free_first.contains(c)));
    // The first step from the start is never counted.
    let (col, row) = free_first[0];
    sim.step(Action::Travel { col, row });
    finish_room(&mut sim);
    assert_eq!(state(&sim, RelicId::WingedBoots)[0], 0);
    // Second step: pick a point that is not a child of the current one.
    let free = travels(&mut sim);
    let children: Vec<(i8, i8)> = {
        let run = sim.g.run();
        let m = run.map.as_ref().unwrap();
        let p = run::current_map_point(&sim.g).unwrap();
        m.p(p).children.iter().map(|c| (m.p(*c).coord.col as i8, m.p(*c).coord.row as i8)).collect()
    };
    assert!(children.iter().all(|c| free.contains(c)));
    let off_path = free.iter().copied().find(|c| !children.contains(c)).expect("seed has no off-path point in row 2");
    sim.step(Action::Travel { col: off_path.0, row: off_path.1 });
    finish_room(&mut sim);
    assert_eq!(state(&sim, RelicId::WingedBoots)[0], 1);
    assert_eq!(relic_b(RelicId::WingedBoots).display_amount(&sim.g, r), Some(2));
    // Following a path costs nothing.
    let children: Vec<(i8, i8)> = {
        let run = sim.g.run();
        let m = run.map.as_ref().unwrap();
        let p = run::current_map_point(&sim.g).unwrap();
        m.p(p).children.iter().map(|c| (m.p(*c).coord.col as i8, m.p(*c).coord.row as i8)).collect()
    };
    sim.step(Action::Travel { col: children[0].0, row: children[0].1 });
    finish_room(&mut sim);
    assert_eq!(state(&sim, RelicId::WingedBoots)[0], 1);
    // Used up after 3: only the children remain travelable.
    set_state(&mut sim, RelicId::WingedBoots, 0, 3);
    assert!(relic_b(RelicId::WingedBoots).is_used_up(&sim.g, r));
    assert!(!hook::should_allow_free_travel(&sim.g));
    let children: Vec<(i8, i8)> = {
        let run = sim.g.run();
        let m = run.map.as_ref().unwrap();
        let p = run::current_map_point(&sim.g).unwrap();
        m.p(p).children.iter().map(|c| (m.p(*c).coord.col as i8, m.p(*c).coord.row as i8)).collect()
    };
    assert_eq!(travels(&mut sim), children);
}

#[test]
fn wongo_customer_appreciation_badge_does_nothing() {
    let mut sim = sandbox(&of(DEF, 12), &[RelicId::WongoCustomerAppreciationBadge]);
    assert!(ported(RelicId::WongoCustomerAppreciationBadge));
    assert_eq!(RelicId::WongoCustomerAppreciationBadge.def().rarity, RelicRarity::Event);
    fight(&mut sim, &[DUMMY]);
    assert_eq!((en(&sim), hand_ids(&sim).len(), block(&sim, P)), (3, 5, 0));
    assert_eq!(state(&sim, RelicId::WongoCustomerAppreciationBadge), [0; 6]);
}

#[test]
fn wongos_mystery_ticket_adds_3_relic_rewards_after_the_5th_combat() {
    let mut sim = new_run("TICKET");
    obtain(&mut sim, RelicId::WongosMysteryTicket);
    let r = sim.g.players[0].relics.iter().find(|r| r.id == RelicId::WongosMysteryTicket).unwrap().uid;
    assert_eq!(relic_b(RelicId::WongosMysteryTicket).display_amount(&sim.g, r), Some(5));
    set_state(&mut sim, RelicId::WongosMysteryTicket, 0, 3);
    let relic_rewards = |sim: &Sim| sim.pending_choice().unwrap().0.items.iter().filter(|i| matches!(i, ChoiceItem::Relic(_))).count();
    fight_to_rewards(&mut sim, EASY, vec![]);
    assert_eq!(relic_rewards(&sim), 0);
    skip_to_map(&mut sim);
    assert_eq!(state(&sim, RelicId::WongosMysteryTicket)[..2], [4, 0]);
    fight_to_rewards(&mut sim, EASY, vec![]);
    assert_eq!(relic_rewards(&sim), 3);
    assert!(relic_b(RelicId::WongosMysteryTicket).is_used_up(&sim.g, r));
    assert_eq!(relic_b(RelicId::WongosMysteryTicket).display_amount(&sim.g, r), None);
    skip_to_map(&mut sim);
    fight_to_rewards(&mut sim, EASY, vec![]);
    assert_eq!(relic_rewards(&sim), 0);
}

#[test]
fn yummy_cookie_upgrades_4_chosen_cards() {
    let mut sim = run_with_deck("COOKIE", &[(STRIKE, 0), (STRIKE, 0), (DEF, 0), (BASH, 0), (STRIKE, 0), (STRIKE, 1)]);
    obtain_via_reward(&mut sim, RelicId::YummyCookie);
    assert_eq!(kind(&sim), SelectKind::DeckForUpgrade);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max, req.option_count), (4, 4, 5));
    for i in [0, 2, 3, 4] {
        select(&mut sim, i);
    }
    let ups: Vec<u8> = sim.g.players[0].deck.iter().map(|c| sim.g.card(*c).upgrade).collect();
    assert_eq!(ups, vec![1, 0, 1, 1, 1, 1]);
}
