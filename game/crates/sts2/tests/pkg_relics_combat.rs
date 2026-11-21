//! Package `relics-combat`: shared Common/Uncommon/Rare/Shop relics whose effects are in combat.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, CardCmd, CardPileCmd, CreatureCmd, Dec, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// An Ironclad fight with the given deck and relics.
fn start(seed: &str, deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game(seed, CharacterId::Ironclad, deck, relics);
    fight(&mut s, monsters);
    s.drain_events();
    s
}

/// Five Defends (all drawn on turn 1) against one Big Dummy.
fn simple(relic: RelicId) -> Sim {
    start("RC", &of(DEF, 5), &[relic], &[DUMMY])
}

fn set_energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().pcs[0].energy = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].energy
}

fn turn(sim: &Sim) -> i32 {
    sim.g.combat().turn_number
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
}

fn find(sim: &Sim, pile: PileType, id: CardId) -> CardUid {
    sim.g.combat().pcs[0].pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
}

/// Plays the first copy of `id`, at the first enemy if it needs a target.
fn go(sim: &mut Sim, id: CardId) {
    let u = find(sim, PileType::Hand, id);
    let t = if card::target_type(&sim.g, u) == TargetType::AnyEnemy { Some(e0(sim)) } else { None };
    play(sim, id, t);
}

/// Generates a card into the hand through the normal command (hooks included).
fn give(sim: &mut Sim, id: CardId, up: u8) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        for _ in 0..up {
            card::upgrade_internal(cx.g, c);
        }
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

/// Gives `id` and plays it with plenty of energy.
fn give_and_play(sim: &mut Sim, id: CardId) {
    give(sim, id, 0);
    let e = en(sim);
    set_energy(sim, 20);
    go(sim, id);
    set_energy(sim, e);
}

/// The player loses `n` HP from a source that is neither a card nor a creature.
fn hurt(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(n), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None).map(|_| ()));
}

fn gain_block(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(n), ValueProp::UNPOWERED, None).map(|_| ()));
}

fn relic_state(sim: &Sim, id: RelicId) -> [i32; 6] {
    sim.g.relic(sim.g.get_relic_of(PlayerId::P0, id).unwrap()).unwrap().state
}

fn shown(sim: &Sim, id: RelicId) -> Option<i32> {
    let r = sim.g.get_relic_of(PlayerId::P0, id).unwrap();
    sts2::core::registry::relic_b(id).display_amount(&sim.g, r)
}

/// Damage events (blocked + unblocked) on `target` among `events`.
fn hits_on(events: &[LogEvent], target: CreatureId) -> Vec<i32> {
    events.iter().filter_map(|e| match e {
        LogEvent::Damage { target: t, blocked, unblocked, .. } if *t == target => Some(blocked + unblocked),
        _ => None,
    }).collect()
}

fn block_gains(events: &[LogEvent]) -> Vec<i32> {
    events.iter().filter_map(|e| match e {
        LogEvent::BlockGained { target, amount } if *target == P => Some(*amount),
        _ => None,
    }).collect()
}

fn heals(events: &[LogEvent]) -> Vec<i32> {
    events.iter().filter_map(|e| match e {
        LogEvent::Healed { target, amount } if *target == P => Some(*amount),
        _ => None,
    }).collect()
}

fn draws(events: &[LogEvent]) -> usize {
    events.iter().filter(|e| matches!(e, LogEvent::CardDrawn { .. })).count()
}

/// Ends the turn and returns the events it produced.
fn end_turn(sim: &mut Sim) -> Vec<LogEvent> {
    sim.drain_events();
    sim.step(Action::EndTurn);
    sim.drain_events()
}

/// Adds a fresh card to the deck through `CardPileCmd.Add`.
fn add_to_deck(sim: &mut Sim, id: CardId) {
    sim.with_cx(|cx| {
        let c = sts2::core::run::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add_to(cx, c, PileType::Deck)?;
        Ok(())
    });
}

/// Wins a fight against a Ten HP Monster with two Strikes; returns the events of the killing blow.
fn win(sim: &mut Sim) -> Vec<LogEvent> {
    fight(sim, &[MonsterId::TenHpMonster]);
    go(sim, STRIKE);
    sim.drain_events();
    go(sim, STRIKE);
    assert_eq!(sim.context(), Context::CombatOver { victory: true });
    sim.drain_events()
}

#[test]
fn every_class_is_ported() {
    sts2::init();
    let src = include_str!("../../../port/ownership.json");
    let start = src.find("\"relics-combat\"").expect("package");
    let list = &src[start..];
    let list = &list[..list.find(']').expect("list end")];
    let names: Vec<&str> = list.split('"').skip(5).step_by(2).collect();
    assert_eq!(names.len(), 67);
    let mut n = 0;
    for id in RelicId::ALL {
        if names.contains(&format!("{id:?}").as_str()) {
            assert!(sts2::core::registry::relic_b(id).ported(), "{id:?}");
            n += 1;
        }
    }
    assert_eq!(n, 67);
}

// ------------------------------------------------------------------ batch 1

#[test]
fn akabeko_gives_vigor_on_turn_one_only() {
    let mut s = simple(RelicId::Akabeko);
    assert_eq!(power(&s, P, PowerId::VigorPower), 8);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::VigorPower), 8, "not applied again");
}

#[test]
fn anchor_gives_block_at_combat_start() {
    let mut s = simple(RelicId::Anchor);
    assert_eq!(block(&s, P), 10);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn art_of_war_gives_energy_after_a_turn_without_attacks() {
    let mut s = simple(RelicId::ArtOfWar);
    assert_eq!(en(&s), 3, "nothing on turn 1");
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 4, "no attacks on turn 1");
    give_and_play(&mut s, STRIKE);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3, "an attack was played on turn 2");
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 4);
    // State is cleared at the end of combat.
    give_and_play(&mut s, STRIKE);
    assert_eq!(relic_state(&s, RelicId::ArtOfWar)[1], 1);
    s.with_cx(|cx| CreatureCmd::kill(cx, cx.enemies()[0], true));
    s.with_cx(|cx| combat::check_win_condition(cx).map(|_| ()));
    assert_eq!(relic_state(&s, RelicId::ArtOfWar)[..2], [0, 0]);
}

#[test]
fn bag_of_marbles_applies_vulnerable_to_all_enemies() {
    let mut s = start("RC", &of(DEF, 5), &[RelicId::BagOfMarbles], &[DUMMY, DUMMY]);
    assert_eq!(power(&s, enemy(&s, 0), PowerId::VulnerablePower), 1);
    assert_eq!(power(&s, enemy(&s, 1), PowerId::VulnerablePower), 1);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, enemy(&s, 0), PowerId::VulnerablePower), 0, "ticked down, not re-applied");
}

#[test]
fn bag_of_preparation_draws_two_more_on_turn_one() {
    let mut s = start("RC", &of(DEF, 10), &[RelicId::BagOfPreparation], &[DUMMY]);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
}

#[test]
fn beating_remnant_caps_hp_loss_per_turn() {
    let mut s = simple(RelicId::BeatingRemnant);
    hurt(&mut s, 12);
    assert_eq!(player_hp(&s), 68);
    hurt(&mut s, 30);
    assert_eq!(player_hp(&s), 60, "20 per turn");
    hurt(&mut s, 5);
    assert_eq!(player_hp(&s), 60);
    end_turns(&mut s, 1);
    hurt(&mut s, 7);
    assert_eq!(player_hp(&s), 53, "reset at the start of the player's turn");
}

#[test]
fn bellows_upgrades_the_first_hand() {
    let mut s = start("RC", &of(DEF, 10), &[RelicId::Bellows], &[DUMMY]);
    assert!(s.g.combat().pcs[0].hand.iter().all(|c| s.g.card(*c).is_upgraded()));
    assert!(s.g.combat().pcs[0].draw.iter().all(|c| !s.g.card(*c).is_upgraded()));
    end_turns(&mut s, 1);
    assert!(s.g.combat().pcs[0].hand.iter().all(|c| !s.g.card(*c).is_upgraded()), "turn 1 only");
}

#[test]
fn black_blood_heals_twelve_after_victory() {
    let mut s = game("RC", CharacterId::Ironclad, &of(STRIKE, 5), &[RelicId::BlackBlood]);
    s.g.creatures[0].hp = 50;
    let ev = win(&mut s);
    assert_eq!(heals(&ev), [12]);
    assert_eq!(player_hp(&s), 62);
}

#[test]
fn blood_vial_heals_two_on_turn_one() {
    let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 5), &[RelicId::BloodVial]);
    s.g.creatures[0].hp = 50;
    fight(&mut s, &[DUMMY]);
    assert_eq!(player_hp(&s), 52);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 52);
}

#[test]
fn book_of_five_rings_heals_every_fifth_card_added() {
    let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 5), &[RelicId::BookOfFiveRings]);
    s.g.creatures[0].hp = 30;
    for _ in 0..4 {
        add_to_deck(&mut s, STRIKE);
    }
    assert_eq!(player_hp(&s), 30);
    assert_eq!(shown(&s, RelicId::BookOfFiveRings), Some(4));
    add_to_deck(&mut s, STRIKE);
    assert_eq!(player_hp(&s), 50, "heal 20");
    assert_eq!(shown(&s, RelicId::BookOfFiveRings), Some(0));
    for _ in 0..5 {
        add_to_deck(&mut s, STRIKE);
    }
    assert_eq!(player_hp(&s), 70);
    // Cards generated in combat do not count.
    fight(&mut s, &[DUMMY]);
    give(&mut s, STRIKE, 0);
    assert_eq!(relic_state(&s, RelicId::BookOfFiveRings)[0], 10);
}

#[test]
fn late_run_relics_are_not_allowed_from_floor_41() {
    for id in [RelicId::BookOfFiveRings, RelicId::LuckyFysh] {
        let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 5), &[]);
        s.g.total_floor = 40;
        assert!(sts2::core::registry::relic_b(id).is_allowed(&s.g));
        s.g.total_floor = 41;
        assert!(!sts2::core::registry::relic_b(id).is_allowed(&s.g));
    }
}

#[test]
fn bread_loses_two_energy_on_turn_one_then_gains_one() {
    let mut s = simple(RelicId::Bread);
    assert_eq!(en(&s), 1, "3 - 2");
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 4);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 4);
}

#[test]
fn candelabra_gives_two_energy_on_turn_two() {
    let mut s = simple(RelicId::Candelabra);
    assert_eq!(en(&s), 3);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 5);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3);
}

#[test]
fn chandelier_gives_three_energy_on_turn_three() {
    let mut s = simple(RelicId::Chandelier);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 6);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3);
}

#[test]
fn captains_wheel_gives_block_on_turn_three() {
    let mut s = simple(RelicId::CaptainsWheel);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
    end_turns(&mut s, 1);
    assert_eq!((turn(&s), block(&s, P)), (3, 18));
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn centennial_puzzle_draws_three_once_per_combat() {
    let mut s = start("RC", &of(DEF, 20), &[RelicId::CentennialPuzzle], &[DUMMY]);
    gain_block(&mut s, 5);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(3), ValueProp::UNPOWERED, None, None).map(|_| ()));
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5, "fully blocked");
    hurt(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 8);
    hurt(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 8);
    // Reset when the combat ends.
    s.with_cx(|cx| CreatureCmd::kill(cx, cx.enemies()[0], true));
    s.with_cx(|cx| combat::check_win_condition(cx).map(|_| ()));
    assert_eq!(relic_state(&s, RelicId::CentennialPuzzle)[0], 0);
}

#[test]
fn chemical_x_adds_two_to_x() {
    let mut s = start("RC", &[(CardId::Whirlwind, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::ChemicalX], &[DUMMY]);
    let e = e0(&s);
    go(&mut s, CardId::Whirlwind);
    assert_eq!(hits_on(&s.drain_events(), e), [5; 5], "3 energy + 2");
    assert_eq!(en(&s), 0);
}

#[test]
fn cloak_clasp_blocks_one_per_card_in_hand() {
    let mut s = simple(RelicId::CloakClasp);
    go(&mut s, DEF);
    let ev = end_turn(&mut s);
    assert_eq!(block_gains(&ev), [4]);
    // An empty hand gives nothing.
    for _ in 0..5 {
        set_energy(&mut s, 3);
        go(&mut s, DEF);
    }
    let ev = end_turn(&mut s);
    assert_eq!(block_gains(&ev), [] as [i32; 0]);
}

#[test]
fn divine_destiny_gives_six_stars_on_turn_one() {
    let mut s = simple(RelicId::DivineDestiny);
    assert_eq!(s.g.combat().pcs[0].stars, 6);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].stars, 6);
}

#[test]
fn festive_popper_hits_all_enemies_on_turn_one() {
    let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 5), &[RelicId::FestivePopper]);
    fight(&mut s, &[DUMMY, DUMMY]);
    let ev = s.drain_events();
    assert_eq!(hits_on(&ev, enemy(&s, 0)), [9]);
    assert_eq!(hits_on(&ev, enemy(&s, 1)), [9]);
    let ev = end_turn(&mut s);
    assert!(hits_on(&ev, enemy(&s, 0)).is_empty());
}

#[test]
fn game_piece_draws_after_a_power() {
    let mut s = start("RC", &of(DEF, 10), &[RelicId::GamePiece], &[DUMMY]);
    s.drain_events();
    give_and_play(&mut s, CardId::Inflame);
    assert_eq!(draws(&s.drain_events()), 1);
    go(&mut s, DEF);
    assert_eq!(draws(&s.drain_events()), 0);
}

#[test]
fn gremlin_horn_gives_energy_and_a_card_per_enemy_death() {
    let mut s = start("RC", &of(STRIKE, 10), &[RelicId::GremlinHorn], &[MonsterId::TenHpMonster, DUMMY]);
    go(&mut s, STRIKE);
    assert_eq!((en(&s), draws(&s.drain_events())), (2, 0));
    go(&mut s, STRIKE);
    assert_eq!((en(&s), draws(&s.drain_events())), (2, 1), "1 - 1 + 1 energy, 1 card");
}

#[test]
fn happy_flower_gives_energy_every_third_turn_across_combats() {
    let mut s = simple(RelicId::HappyFlower);
    assert_eq!((en(&s), shown(&s, RelicId::HappyFlower)), (3, Some(1)));
    end_turns(&mut s, 1);
    assert_eq!((en(&s), shown(&s, RelicId::HappyFlower)), (3, Some(2)));
    end_turns(&mut s, 1);
    assert_eq!((en(&s), shown(&s, RelicId::HappyFlower)), (4, Some(0)));
    end_turns(&mut s, 2);
    assert_eq!(en(&s), 3);
    // The counter is saved: the next combat's first turn is the third.
    s.with_cx(|cx| CreatureCmd::kill(cx, cx.enemies()[0], true));
    s.with_cx(|cx| combat::check_win_condition(cx).map(|_| ()));
    s.end_combat();
    fight(&mut s, &[DUMMY]);
    assert_eq!(en(&s), 4);
}

// ------------------------------------------------------------------ batch 2

fn kill_enemies_and_end(s: &mut Sim) {
    s.with_cx(|cx| {
        let e = cx.enemies();
        CreatureCmd::kill_all(cx, &e, true)
    });
    s.with_cx(|cx| combat::check_win_condition(cx).map(|_| ()));
    s.end_combat();
}

fn strikes(s: &mut Sim, n: usize) {
    for _ in 0..n {
        give(s, STRIKE, 0);
        set_energy(s, 20);
        go(s, STRIKE);
    }
}

#[test]
fn horn_cleat_gives_block_on_turn_two() {
    let mut s = simple(RelicId::HornCleat);
    assert_eq!(block(&s, P), 0);
    end_turns(&mut s, 1);
    assert_eq!((turn(&s), block(&s, P)), (2, 14));
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn ice_cream_keeps_unspent_energy() {
    let mut s = simple(RelicId::IceCream);
    assert_eq!(en(&s), 3);
    go(&mut s, DEF);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 5, "2 kept + 3");
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 8);
}

#[test]
fn infused_core_channels_three_lightning_and_adds_one_damage() {
    let mut s = game("RC", CharacterId::Defect, &of(CardId::DefendDefect, 5), &[RelicId::InfusedCore]);
    fight(&mut s, &[DUMMY]);
    let orbs: Vec<OrbId> = s.g.combat().pcs[0].orbs.iter().map(|o| o.id).collect();
    assert_eq!(orbs, [OrbId::LightningOrb; 3]);
    let e = e0(&s);
    let ev = end_turn(&mut s);
    assert_eq!(hits_on(&ev, e), [4, 4, 4], "passive 3 + 1");
    assert_eq!(s.g.combat().pcs[0].orbs.len(), 3, "turn 1 only");
}

#[test]
fn intimidating_helmet_blocks_for_cards_costing_two_or_more() {
    let mut s = start("RC", &[(CardId::Bash, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)], &[RelicId::IntimidatingHelmet], &[DUMMY]);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 0);
    go(&mut s, CardId::Bash);
    assert_eq!(block(&s, P), 4);
}

#[test]
fn joss_paper_draws_per_five_exhausts() {
    let mut s = start("RC", &of(DEF, 20), &[RelicId::JossPaper], &[DUMMY]);
    for i in 0..4 {
        let c = s.g.combat().pcs[0].hand[0];
        s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
        assert_eq!(shown(&s, RelicId::JossPaper), Some(i + 1));
    }
    assert_eq!(draws(&s.drain_events()), 0);
    let c = s.g.combat().pcs[0].hand[0];
    s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
    assert_eq!(draws(&s.drain_events()), 1);
    assert_eq!(shown(&s, RelicId::JossPaper), Some(0));
}

#[test]
fn joss_paper_counts_ethereal_exhausts_at_end_of_turn() {
    let mut s = start("RC", &of(DEF, 20), &[RelicId::JossPaper], &[DUMMY]);
    for _ in 0..4 {
        let c = s.g.combat().pcs[0].hand[0];
        s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
    }
    give(&mut s, CardId::Dazed, 0);
    give(&mut s, CardId::Dazed, 0);
    let ev = end_turn(&mut s);
    assert_eq!(relic_state(&s, RelicId::JossPaper)[..2], [1, 0], "(4 + 2) % 5, ethereal count cleared");
    assert_eq!(draws(&ev), 6, "1 from the relic, then the hand draw");
}

#[test]
fn kunai_gives_dexterity_every_third_attack_in_a_turn() {
    let mut s = simple(RelicId::Kunai);
    strikes(&mut s, 2);
    assert_eq!((power(&s, P, PowerId::DexterityPower), shown(&s, RelicId::Kunai)), (0, Some(2)));
    end_turns(&mut s, 1);
    strikes(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 0, "the count resets each turn");
    strikes(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 1);
    strikes(&mut s, 3);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 2);
    kill_enemies_and_end(&mut s);
    assert_eq!(shown(&s, RelicId::Kunai), None);
}

#[test]
fn shuriken_gives_strength_every_third_attack_in_a_turn() {
    let mut s = simple(RelicId::Shuriken);
    strikes(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    end_turns(&mut s, 1);
    strikes(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0, "the count resets each turn");
    strikes(&mut s, 1);
    assert_eq!((power(&s, P, PowerId::StrengthPower), shown(&s, RelicId::Shuriken)), (1, Some(0)));
    give_and_play(&mut s, DEF);
    assert_eq!(shown(&s, RelicId::Shuriken), Some(0), "skills do not count");
}

#[test]
fn ornamental_fan_blocks_every_third_attack_in_a_turn() {
    let mut s = simple(RelicId::OrnamentalFan);
    strikes(&mut s, 2);
    assert_eq!(block(&s, P), 0);
    strikes(&mut s, 1);
    assert_eq!(block(&s, P), 4);
    end_turns(&mut s, 1);
    strikes(&mut s, 2);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn kusarigama_hits_a_random_enemy_every_third_attack() {
    let mut s = simple(RelicId::Kusarigama);
    let e = e0(&s);
    strikes(&mut s, 2);
    s.drain_events();
    strikes(&mut s, 1);
    assert_eq!(hits_on(&s.drain_events(), e), [6, 6], "the Strike, then the relic");
    // Unpowered: Strength does not change the relic's 6.
    apply_power(&mut s, P, PowerId::StrengthPower, 2);
    strikes(&mut s, 3);
    assert_eq!(hits_on(&s.drain_events(), e), [8, 8, 8, 6]);
    // Reset at the end of the player's turn.
    strikes(&mut s, 2);
    end_turns(&mut s, 1);
    assert_eq!(shown(&s, RelicId::Kusarigama), Some(0));
}

#[test]
fn kusarigama_draws_its_target_from_combat_targets() {
    let mut s = start("RC", &of(DEF, 5), &[RelicId::Kusarigama], &[DUMMY, DUMMY, DUMMY]);
    strikes(&mut s, 2);
    let mut probe = s.g.rngs[Stream::CombatTargets as usize].clone();
    let expect = enemy(&s, probe.next_int(3) as usize);
    s.drain_events();
    strikes(&mut s, 1);
    let ev = s.drain_events();
    let relic_hit: Vec<CreatureId> = ev.iter().filter_map(|e| match e {
        LogEvent::Damage { target, .. } => Some(*target),
        _ => None,
    }).collect();
    assert_eq!(relic_hit.last(), Some(&expect));
}

#[test]
fn lantern_gives_energy_on_turn_one() {
    let mut s = simple(RelicId::Lantern);
    assert_eq!(en(&s), 4);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3);
}

#[test]
fn letter_opener_hits_all_enemies_every_third_skill() {
    let mut s = start("RC", &of(DEF, 5), &[RelicId::LetterOpener], &[DUMMY, DUMMY]);
    go(&mut s, DEF);
    give_and_play(&mut s, DEF);
    s.drain_events();
    give_and_play(&mut s, DEF);
    let ev = s.drain_events();
    assert_eq!((hits_on(&ev, enemy(&s, 0)), hits_on(&ev, enemy(&s, 1))), (vec![5], vec![5]));
    // The count is cleared at the start of later turns.
    give_and_play(&mut s, DEF);
    give_and_play(&mut s, DEF);
    end_turns(&mut s, 1);
    assert_eq!(shown(&s, RelicId::LetterOpener), Some(0));
    give_and_play(&mut s, DEF);
    assert!(hits_on(&s.drain_events(), enemy(&s, 0)).is_empty());
}

#[test]
fn lizard_tail_prevents_death_once() {
    let mut s = simple(RelicId::LizardTail);
    let tail = s.g.get_relic_of(PlayerId::P0, RelicId::LizardTail).unwrap();
    assert!(!sts2::core::registry::relic_b(RelicId::LizardTail).is_used_up(&s.g, tail));
    hurt(&mut s, 999);
    assert_eq!(player_hp(&s), 40, "50% of 80");
    assert!(sts2::core::registry::relic_b(RelicId::LizardTail).is_used_up(&s.g, tail));
    hurt(&mut s, 999);
    assert_eq!(player_hp(&s), 0);
}

#[test]
fn lucky_fysh_gives_gold_per_card_added_to_the_deck() {
    let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 5), &[RelicId::LuckyFysh]);
    let g0 = s.g.players[0].gold;
    add_to_deck(&mut s, STRIKE);
    add_to_deck(&mut s, STRIKE);
    assert_eq!(s.g.players[0].gold - g0, 30);
    fight(&mut s, &[DUMMY]);
    give(&mut s, STRIKE, 0);
    assert_eq!(s.g.players[0].gold - g0, 30, "combat cards do not count");
}

#[test]
fn meat_on_the_bone_heals_at_or_below_half_hp() {
    let mut s = game("RC", CharacterId::Ironclad, &of(STRIKE, 5), &[RelicId::MeatOnTheBone]);
    s.g.creatures[0].hp = 40;
    let ev = win(&mut s);
    assert_eq!((heals(&ev), player_hp(&s)), (vec![12], 52));
    let mut s = game("RC", CharacterId::Ironclad, &of(STRIKE, 5), &[RelicId::MeatOnTheBone]);
    s.g.creatures[0].hp = 41;
    let ev = win(&mut s);
    assert_eq!((heals(&ev), player_hp(&s)), (vec![], 41));
}

#[test]
fn mercury_hourglass_hits_all_enemies_every_turn() {
    let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 5), &[RelicId::MercuryHourglass]);
    fight(&mut s, &[DUMMY, DUMMY]);
    let ev = s.drain_events();
    assert_eq!((hits_on(&ev, enemy(&s, 0)), hits_on(&ev, enemy(&s, 1))), (vec![3], vec![3]));
    apply_power(&mut s, P, PowerId::StrengthPower, 4);
    let ev = end_turn(&mut s);
    assert_eq!(hits_on(&ev, enemy(&s, 1)), [3], "unpowered");
}

#[test]
fn miniature_cannon_adds_three_to_upgraded_attacks() {
    let mut s = start("RC", &[(STRIKE, 1), (STRIKE, 1), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[RelicId::MiniatureCannon], &[DUMMY]);
    let e = e0(&s);
    let plus = s.g.combat().pcs[0].hand.iter().copied().position(|c| s.g.card(c).is_upgraded()).unwrap() as u8;
    s.step(Action::PlayCard { hand: plus, target: Some(e) });
    assert_eq!(hits_on(&s.drain_events(), e), [12], "9 + 3");
    let plain = s.g.combat().pcs[0].hand.iter().copied().position(|c| s.g.card(c).id == STRIKE && !s.g.card(c).is_upgraded()).unwrap() as u8;
    s.step(Action::PlayCard { hand: plain, target: Some(e) });
    assert_eq!(hits_on(&s.drain_events(), e), [6]);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let plus = s.g.combat().pcs[0].hand.iter().copied().position(|c| s.g.card(c).is_upgraded()).unwrap() as u8;
    s.step(Action::PlayCard { hand: plus, target: Some(e) });
    assert_eq!(hits_on(&s.drain_events(), e), [18], "(9 + 3) * 1.5");
}

#[test]
fn mummified_hand_makes_a_costly_card_free_after_a_power() {
    let mut s = simple(RelicId::MummifiedHand);
    let free = |s: &Sim| s.g.combat().pcs[0].hand.iter().filter(|c| card::cost(&s.g, **c) == 0).count();
    let mut probe = s.g.rngs[Stream::CombatCardSelection as usize].clone();
    let expect = s.g.combat().pcs[0].hand[probe.next_int(5) as usize];
    give_and_play(&mut s, CardId::Inflame);
    assert_eq!(free(&s), 1);
    assert_eq!(card::cost(&s.g, expect), 0, "one CombatCardSelection draw over the five Defends");
    give_and_play(&mut s, CardId::Inflame);
    assert_eq!(free(&s), 2, "prefers a card that still costs something");
    end_turns(&mut s, 1);
    assert_eq!(free(&s), 0, "this turn only");
}

#[test]
fn mystic_lighter_adds_nine_to_enchanted_attacks() {
    use sts2::core::prelude::EnchantInst;
    let mut s = start("RC", &of(STRIKE, 5), &[RelicId::MysticLighter], &[DUMMY]);
    let e = e0(&s);
    let c = s.g.combat().pcs[0].hand[0];
    s.g.card_mut(c).enchant = Some(EnchantInst { id: EnchantmentId::Nimble, amount: 1, disabled: false, state: [0; 2] });
    s.step(Action::PlayCard { hand: 1, target: Some(e) });
    assert_eq!(hits_on(&s.drain_events(), e), [6]);
    s.step(Action::PlayCard { hand: 0, target: Some(e) });
    assert_eq!(hits_on(&s.drain_events(), e), [15], "6 + 9");
}

#[test]
fn nunchaku_gives_energy_every_tenth_attack_across_combats() {
    let mut s = simple(RelicId::Nunchaku);
    strikes(&mut s, 9);
    assert_eq!((en(&s), shown(&s, RelicId::Nunchaku)), (19, Some(9)));
    kill_enemies_and_end(&mut s);
    fight(&mut s, &[DUMMY]);
    strikes(&mut s, 1);
    assert_eq!((en(&s), shown(&s, RelicId::Nunchaku)), (20, Some(0)), "20 - 1 + 1");
}

#[test]
fn orichalcum_blocks_when_ending_the_turn_without_block() {
    let mut s = simple(RelicId::Orichalcum);
    assert_eq!(block_gains(&end_turn(&mut s)), [6]);
    go(&mut s, DEF);
    assert_eq!(block_gains(&end_turn(&mut s)), [] as [i32; 0]);
}

#[test]
fn parrying_shield_hits_when_ending_the_turn_with_ten_block() {
    let mut s = simple(RelicId::ParryingShield);
    let e = e0(&s);
    gain_block(&mut s, 9);
    assert!(hits_on(&end_turn(&mut s), e).is_empty());
    gain_block(&mut s, 10);
    assert_eq!(hits_on(&end_turn(&mut s), e), [6]);
}

#[test]
fn pen_nib_doubles_every_tenth_attack() {
    let mut s = simple(RelicId::PenNib);
    let e = e0(&s);
    strikes(&mut s, 9);
    assert_eq!(hits_on(&s.drain_events(), e), [6; 9]);
    assert_eq!(shown(&s, RelicId::PenNib), Some(9));
    // The preview of a card in hand is already doubled.
    let c = give(&mut s, STRIKE, 0);
    let preview = s.with_cx(|cx| Ok(sts2::core::prelude::hook::modify_damage(cx.g, Some(e), Some(P), Dec::from_i32(6), ValueProp::MOVE, Some(c), sts2::core::prelude::hook::DamageHooks::ALL, sts2::core::prelude::hook::CardPreviewMode::None).0));
    assert_eq!(preview, Dec::from_i32(12));
    set_energy(&mut s, 20);
    go(&mut s, STRIKE);
    assert_eq!(hits_on(&s.drain_events(), e), [12]);
    assert_eq!(relic_state(&s, RelicId::PenNib)[..2], [0, 0], "the doubled card is forgotten after its play");
    strikes(&mut s, 1);
    assert_eq!(hits_on(&s.drain_events(), e), [6]);
}

#[test]
fn pen_nib_doubles_fractional_damage_before_truncation() {
    let mut s = simple(RelicId::PenNib);
    let e = e0(&s);
    let r = s.g.get_relic_of(PlayerId::P0, RelicId::PenNib).unwrap();
    s.g.relic_mut(r).unwrap().state[0] = 9;
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    strikes(&mut s, 1);
    assert_eq!(hits_on(&s.drain_events(), e), [9], "6 * 0.75 * 2");
}

#[test]
fn pen_nib_killing_blow_clears_the_reference() {
    let mut s = game("RC", CharacterId::Ironclad, &of(STRIKE, 5), &[RelicId::PenNib]);
    let r = s.g.get_relic_of(PlayerId::P0, RelicId::PenNib).unwrap();
    s.g.relic_mut(r).unwrap().state[0] = 9;
    fight(&mut s, &[MonsterId::TenHpMonster]);
    go(&mut s, STRIKE);
    assert_eq!(s.context(), Context::CombatOver { victory: true }, "12 damage");
    assert_eq!(relic_state(&s, RelicId::PenNib)[..2], [0, 0], "the win check runs after the play, so AfterCardPlayed still fires");
}

#[test]
fn pen_nib_reference_left_over_at_combat_end_goes_stale() {
    let mut s = simple(RelicId::PenNib);
    let r = s.g.get_relic_of(PlayerId::P0, RelicId::PenNib).unwrap();
    // A play that was cut short (the owner died mid-play) leaves the reference set.
    s.g.relic_mut(r).unwrap().state[1] = s.g.combat().pcs[0].hand[0].0 as i32 + 1;
    kill_enemies_and_end(&mut s);
    assert_eq!(relic_state(&s, RelicId::PenNib)[1], -1);
    // As in C#, a stale reference matches no card and suppresses the in-hand preview until the next tenth attack.
    fight(&mut s, &[DUMMY]);
    let e = e0(&s);
    s.g.relic_mut(r).unwrap().state[0] = 9;
    let c = s.g.combat().pcs[0].hand[0];
    let preview = s.with_cx(|cx| Ok(sts2::core::prelude::hook::modify_damage(cx.g, Some(e), Some(P), Dec::from_i32(6), ValueProp::MOVE, Some(c), sts2::core::prelude::hook::DamageHooks::ALL, sts2::core::prelude::hook::CardPreviewMode::None).0));
    assert_eq!(preview, Dec::from_i32(6));
    s.drain_events();
    strikes(&mut s, 1);
    assert_eq!(hits_on(&s.drain_events(), e), [12]);
    assert_eq!(relic_state(&s, RelicId::PenNib)[..2], [0, 0]);
}

#[test]
fn pendulum_draws_every_third_turn() {
    let mut s = start("RC", &of(DEF, 20), &[RelicId::Pendulum], &[DUMMY]);
    assert_eq!((s.g.combat().pcs[0].hand.len(), shown(&s, RelicId::Pendulum)), (5, Some(1)));
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    end_turns(&mut s, 1);
    assert_eq!((s.g.combat().pcs[0].hand.len(), shown(&s, RelicId::Pendulum)), (6, Some(0)));
}

// ------------------------------------------------------------------ batch 3

#[test]
fn petrified_toad_procures_a_potion_shaped_rock() {
    let s = simple(RelicId::PetrifiedToad);
    let potions: Vec<PotionId> = s.g.players[0].potions.iter().flatten().map(|p| p.id).collect();
    assert_eq!(potions, [PotionId::PotionShapedRock]);
}

#[test]
fn phylactery_unbound_summons_five_then_two_each_turn() {
    let mut s = game("RC", CharacterId::Necrobinder, &of(CardId::DefendNecrobinder, 5), &[RelicId::PhylacteryUnbound]);
    fight(&mut s, &[DUMMY]);
    let osty = s.g.osty_of(PlayerId::P0).expect("Osty");
    assert_eq!((s.g.creature(osty).max_hp, s.g.creature(osty).hp), (7, 7), "5 + 2");
    end_turns(&mut s, 1);
    assert_eq!(s.g.creature(osty).max_hp, 9);
}

#[test]
fn pocketwatch_draws_three_more_after_a_turn_of_three_or_fewer_cards() {
    let mut s = start("RC", &of(DEF, 30), &[RelicId::Pocketwatch], &[DUMMY]);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5, "never on turn 1");
    for _ in 0..3 {
        go(&mut s, DEF);
    }
    assert_eq!(shown(&s, RelicId::Pocketwatch), Some(3));
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 8);
    for _ in 0..4 {
        set_energy(&mut s, 3);
        go(&mut s, DEF);
    }
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5, "4 cards > threshold 3");
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 8);
}

#[test]
fn rainbow_ring_triggers_once_per_turn_on_attack_skill_power() {
    let mut s = simple(RelicId::RainbowRing);
    strikes(&mut s, 1);
    give_and_play(&mut s, DEF);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 0);
    give_and_play(&mut s, CardId::Inflame);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (3, 1), "Inflame 2 + 1");
    strikes(&mut s, 1);
    give_and_play(&mut s, DEF);
    give_and_play(&mut s, CardId::Inflame);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (5, 1), "once per turn");
    end_turns(&mut s, 1);
    strikes(&mut s, 1);
    give_and_play(&mut s, DEF);
    give_and_play(&mut s, CardId::Inflame);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (8, 2));
}

#[test]
fn razor_tooth_upgrades_played_attacks_and_skills() {
    let mut s = start("RC", &[(STRIKE, 0), (DEF, 0), (DEF, 1), (DEF, 1), (DEF, 1)], &[RelicId::RazorTooth], &[DUMMY]);
    let strike = find(&s, PileType::Hand, STRIKE);
    go(&mut s, STRIKE);
    assert!(s.g.card(strike).is_upgraded());
    let def = s.g.combat().pcs[0].hand.iter().copied().find(|c| !s.g.card(*c).is_upgraded()).unwrap();
    let idx = s.g.combat().pcs[0].hand.iter().position(|c| *c == def).unwrap() as u8;
    s.step(Action::PlayCard { hand: idx, target: None });
    assert!(s.g.card(def).is_upgraded());
    assert!(!s.g.players[0].deck.iter().any(|c| s.g.card(*c).id == STRIKE && s.g.card(*c).is_upgraded()), "combat copies only");
}

#[test]
fn red_mask_applies_weak_to_all_enemies() {
    let s = start("RC", &of(DEF, 5), &[RelicId::RedMask], &[DUMMY, DUMMY]);
    assert_eq!(power(&s, enemy(&s, 0), PowerId::WeakPower), 1);
    assert_eq!(power(&s, enemy(&s, 1), PowerId::WeakPower), 1);
}

#[test]
fn ring_of_the_drake_draws_two_more_for_three_turns() {
    let mut s = start("RC", &of(DEF, 40), &[RelicId::RingOfTheDrake], &[DUMMY]);
    for _ in 0..3 {
        assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
        end_turns(&mut s, 1);
    }
    assert_eq!((turn(&s), s.g.combat().pcs[0].hand.len()), (4, 5));
}

#[test]
fn ringing_triangle_retains_the_first_hand() {
    let mut s = start("RC", &of(DEF, 40), &[RelicId::RingingTriangle], &[DUMMY]);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 10);
    go(&mut s, DEF);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5, "flushed from turn 2 on");
}

#[test]
fn ripple_basin_blocks_after_a_turn_without_attacks() {
    let mut s = simple(RelicId::RippleBasin);
    assert_eq!(block_gains(&end_turn(&mut s)), [4]);
    strikes(&mut s, 1);
    assert_eq!(block_gains(&end_turn(&mut s)), [] as [i32; 0]);
    assert_eq!(block_gains(&end_turn(&mut s)), [4], "only this turn's attacks count");
}

#[test]
fn screaming_flagon_hits_all_enemies_with_an_empty_hand() {
    let mut s = start("RC", &of(DEF, 5), &[RelicId::ScreamingFlagon], &[DUMMY, DUMMY]);
    let ev = end_turn(&mut s);
    assert!(hits_on(&ev, enemy(&s, 0)).is_empty());
    for _ in 0..5 {
        set_energy(&mut s, 3);
        go(&mut s, DEF);
    }
    let ev = end_turn(&mut s);
    assert_eq!((hits_on(&ev, enemy(&s, 0)), hits_on(&ev, enemy(&s, 1))), (vec![20], vec![20]));
}

#[test]
fn sparkling_rouge_gives_strength_and_dexterity_on_turn_three() {
    let mut s = simple(RelicId::SparklingRouge);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    end_turns(&mut s, 1);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (1, 1));
    end_turns(&mut s, 1);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (1, 1));
}

#[test]
fn strike_dummy_adds_three_to_strikes() {
    let mut s = start("RC", &[(CardId::Bash, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[RelicId::StrikeDummy], &[DUMMY]);
    let e = e0(&s);
    go(&mut s, STRIKE);
    assert_eq!(hits_on(&s.drain_events(), e), [9]);
    go(&mut s, CardId::Bash);
    assert_eq!(hits_on(&s.drain_events(), e), [8], "not a Strike");
    set_energy(&mut s, 1);
    go(&mut s, STRIKE);
    assert_eq!(hits_on(&s.drain_events(), e), [13], "(6 + 3) * 1.5 Vulnerable");
}

#[test]
fn sturdy_clamp_keeps_up_to_ten_block() {
    let mut s = simple(RelicId::SturdyClamp);
    gain_block(&mut s, 15);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 10);
    s.with_cx(|cx| CreatureCmd::lose_block(cx, P, Dec::from_i32(3)));
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 7);
}

#[test]
fn the_abacus_blocks_on_shuffle() {
    let mut s = simple(RelicId::TheAbacus);
    assert_eq!(block(&s, P), 0, "the initial shuffle is not a shuffle");
    let ev = end_turn(&mut s);
    assert_eq!(block_gains(&ev), [6]);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn toolbox_offers_three_colorless_cards_on_turn_one() {
    let mut s = game("RC", CharacterId::Ironclad, &of(DEF, 10), &[RelicId::Toolbox]);
    fight(&mut s, &[DUMMY]);
    let (req, _) = s.pending_choice().expect("a choice");
    let options = req.cards.clone();
    assert_eq!(options.len(), 3);
    let colorless = sts2::core::prelude::CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool);
    let mut ids: Vec<CardId> = options.iter().map(|c| s.g.card(*c).id).collect();
    assert!(ids.iter().all(|c| colorless.contains(c)));
    ids.dedup();
    assert_eq!(ids.len(), 3, "distinct");
    s.step(Action::Select { idx: 1 });
    assert!(s.pending_choice().is_none());
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
    assert!(s.g.combat().pcs[0].hand.contains(&options[1]));
    end_turns(&mut s, 1);
    assert!(s.pending_choice().is_none(), "turn 1 only");
}

#[test]
fn tungsten_rod_reduces_hp_loss_by_one() {
    let mut s = simple(RelicId::TungstenRod);
    hurt(&mut s, 5);
    assert_eq!(player_hp(&s), 76);
    hurt(&mut s, 1);
    assert_eq!(player_hp(&s), 76);
}

#[test]
fn tuning_fork_blocks_every_tenth_skill_across_combats() {
    let mut s = simple(RelicId::TuningFork);
    for _ in 0..9 {
        give_and_play(&mut s, DEF);
    }
    assert_eq!(shown(&s, RelicId::TuningFork), Some(9));
    kill_enemies_and_end(&mut s);
    fight(&mut s, &[DUMMY]);
    s.drain_events();
    go(&mut s, DEF);
    assert_eq!(block_gains(&s.drain_events()), [5, 7]);
    assert_eq!(shown(&s, RelicId::TuningFork), Some(0));
}

#[test]
fn unceasing_top_draws_when_the_hand_empties() {
    let mut s = start("RC", &of(DEF, 10), &[RelicId::UnceasingTop], &[DUMMY]);
    for _ in 0..4 {
        set_energy(&mut s, 3);
        go(&mut s, DEF);
    }
    assert_eq!(draws(&s.drain_events()), 0);
    go(&mut s, DEF);
    assert_eq!((draws(&s.drain_events()), s.g.combat().pcs[0].hand.len()), (1, 1));
}

#[test]
fn unsettling_lamp_doubles_the_first_cards_debuffs() {
    let mut s = start("RC", &[(CardId::Bash, 0), (CardId::Bash, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::UnsettlingLamp], &[DUMMY]);
    let e = e0(&s);
    // Debuffs without a card source neither trigger nor use it up.
    s.with_cx(|cx| PowerCmd::apply(cx, PowerId::WeakPower, e, Dec::ONE, Some(P), None).map(|_| ()));
    assert_eq!(power(&s, e, PowerId::WeakPower), 1);
    set_energy(&mut s, 4);
    go(&mut s, CardId::Bash);
    assert_eq!(power(&s, e, PowerId::VulnerablePower), 4, "2 doubled");
    assert_eq!(relic_state(&s, RelicId::UnsettlingLamp)[2], 1);
    go(&mut s, CardId::Bash);
    assert_eq!(power(&s, e, PowerId::VulnerablePower), 6, "once per combat");
    kill_enemies_and_end(&mut s);
    assert_eq!(relic_state(&s, RelicId::UnsettlingLamp)[..3], [0, 0, 0]);
}

#[test]
fn unsettling_lamp_doubles_a_temporary_strength_loss_once() {
    let mut s = start("RC", &of(DEF, 5), &[RelicId::UnsettlingLamp], &[DUMMY]);
    let e = e0(&s);
    give(&mut s, CardId::DarkShackles, 0);
    let amount = s.g.card(find(&s, PileType::Hand, CardId::DarkShackles)).var_int(Var::StrengthLoss);
    assert_eq!(amount, 9);
    go(&mut s, CardId::DarkShackles);
    assert_eq!(power(&s, e, PowerId::StrengthPower), -18, "the temporary power is doubled, its inner Strength is not doubled again");
    assert_eq!(power(&s, e, PowerId::DarkShacklesPower), 18);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, e, PowerId::StrengthPower), 0);
}

#[test]
fn vambrace_doubles_the_first_cards_block() {
    let mut s = simple(RelicId::Vambrace);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 7, "5 * 0.75 * 2 = 7.5");
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 10, "once per combat");
    kill_enemies_and_end(&mut s);
    fight(&mut s, &[DUMMY]);
    gain_block(&mut s, 3);
    assert_eq!(block(&s, P), 3, "block without a card is not doubled and does not use it up");
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 13);
}

#[test]
fn vexing_puzzlebox_adds_a_free_character_card_on_turn_one() {
    let mut s = start("RC", &of(DEF, 10), &[RelicId::VexingPuzzlebox], &[DUMMY]);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
    let extra: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(extra.len(), 1);
    let pool = sts2::core::prelude::CardFactory::unlocked_cards(CardPoolId::IroncladCardPool);
    assert!(pool.contains(&s.g.card(extra[0]).id));
    if !s.g.card(extra[0]).cost.costs_x {
        assert_eq!(card::cost(&s.g, extra[0]), 0);
    }
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
}

// ------------------------------------------------------------------ parked hook choices

/// Gremlin Horn + Stratagem with an empty draw pile: the horn's draw shuffles, Stratagem asks.
fn horn_and_stratagem(deck: &[(CardId, u8)], monsters: &[MonsterId]) -> Sim {
    let mut s = start("RC", deck, &[RelicId::GremlinHorn], monsters);
    s.verify_replay = true;
    apply_power(&mut s, P, PowerId::StratagemPower, 1);
    set_energy(&mut s, 10);
    s
}

#[test]
fn choice_raised_in_a_death_hook_waits_for_the_rest_of_the_card() {
    let mut s = horn_and_stratagem(&[(STRIKE, 0), (CardId::PommelStrike, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[MonsterId::TenHpMonster, DUMMY]);
    for _ in 0..3 {
        go(&mut s, DEF);
    }
    go(&mut s, STRIKE);
    assert!(pile_ids(&s, PileType::Draw).is_empty() && hand_ids(&s) == vec![CardId::PommelStrike]);
    // The kill: the horn gains energy and shuffles for its draw, Stratagem's pick parks the horn;
    // Pommel Strike then draws its own card, and only after the play is the pick shown.
    go(&mut s, CardId::PommelStrike);
    assert_eq!(s.context(), Context::Choice(SelectKind::CombatPile));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 3, "four cards were shuffled; Pommel Strike drew one before the pick");
    assert_eq!(hand_ids(&s).len(), 1, "Pommel Strike's draw");
    // Saving and loading with the parked listener pending gives the same continuation.
    let mut t = Sim::from_bytes(&s.to_bytes()).expect("load");
    for sim in [&mut s, &mut t] {
        sim.step(Action::Select { idx: 0 });
        if sim.context() != Context::CombatPlay {
            sim.step(Action::Confirm);
        }
        assert_eq!(sim.context(), Context::CombatPlay);
        assert_eq!(hand_ids(sim).len(), 3, "the picked card and the horn's draw");
        assert_eq!(pile_ids(sim, PileType::Draw).len(), 1);
    }
    assert_eq!(s.state_hash(), t.state_hash());
}

#[test]
fn parked_death_hook_choice_is_dropped_when_the_combat_ends() {
    let mut s = horn_and_stratagem(&[(CardId::Whirlwind, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    apply_power(&mut s, P, PowerId::StrengthPower, 10);
    let second = enemy(&s, 1);
    s.with_cx(|cx| {
        cx.creature_mut(second).max_hp = 20;
        cx.creature_mut(second).hp = 20;
        Ok(())
    });
    go(&mut s, DEF);
    go(&mut s, DEF);
    // Two hits on everyone: the first kills one enemy and parks the horn at Stratagem's pick,
    // the second kills the other and ends the combat.
    set_energy(&mut s, 2);
    go(&mut s, CardId::Whirlwind);
    assert!(!matches!(s.context(), Context::Choice(_)), "the pick is never shown: {:?}", s.context());
    assert!(!s.in_combat());
}
