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
