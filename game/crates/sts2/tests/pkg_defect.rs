//! Package `defect`: Defect cards, their powers, relics and potions, and the five orbs.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, CardPileCmd, Dec, OrbCmd, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendDefect;
const STRIKE: CardId = CardId::StrikeDefect;
const L: OrbId = OrbId::LightningOrb;
const F: OrbId = OrbId::FrostOrb;
const D: OrbId = OrbId::DarkOrb;
const G: OrbId = OrbId::GlassOrb;
const PL: OrbId = OrbId::PlasmaOrb;

// ------------------------------------------------------------------ helpers

fn energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().energy = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().energy
}

/// A Defect fight with 20 energy on turn 1 (so costs never get in the way).
fn start(seed: &str, deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game(seed, CharacterId::Defect, deck, relics);
    fight(&mut s, monsters);
    energy(&mut s, 20);
    s
}

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// `card` plus four Defends in hand against one Big Dummy.
fn solo(c: CardId, up: u8) -> Sim {
    start("DF", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
}

/// A hand of exactly `cards` against one Big Dummy.
fn hand_of(cards: &[(CardId, u8)]) -> Sim {
    start("DF", cards, &[], &[DUMMY])
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
}

fn find(sim: &Sim, pile: PileType, id: CardId) -> CardUid {
    sim.g.combat().pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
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
        let c = combat::create_card(cx.g, id);
        for _ in 0..up {
            card::upgrade_internal(cx.g, c);
        }
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

/// Puts a fresh card into a pile without the "generated" hooks.
fn put(sim: &mut Sim, id: CardId, pile: PileType) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, id);
        CardPileCmd::add(cx, c, pile, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
}

fn chan(sim: &mut Sim, id: OrbId) {
    sim.with_cx(|cx| OrbCmd::channel(cx, id));
}

fn orbs(sim: &Sim) -> Vec<OrbId> {
    sim.g.combat().orbs.iter().map(|o| o.id).collect()
}

fn orb_value(sim: &Sim, i: usize) -> Dec {
    sim.g.combat().orbs[i].value
}

fn cap(sim: &Sim) -> i32 {
    sim.g.combat().orb_capacity
}

fn passive(sim: &mut Sim, i: usize, target: Option<CreatureId>) {
    let o = sim.g.combat().orbs[i].uid;
    sim.with_cx(|cx| OrbCmd::passive(cx, o, target));
}

fn evoke_next(sim: &mut Sim) {
    sim.with_cx(|cx| OrbCmd::evoke_next(cx, true));
}

fn cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost(&sim.g, c)
}

fn counter(sim: &Sim, s: Stream) -> i32 {
    sim.g.rngs[s as usize].counter()
}

/// Damage dealt to the Big Dummy by playing `c` from a `solo` hand.
fn dealt(c: CardId, up: u8) -> i32 {
    let mut s = solo(c, up);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, c);
    h - hp(&s, e)
}

/// Plays `c` from a `solo` hand and returns the sim.
fn played(c: CardId, up: u8) -> Sim {
    let mut s = solo(c, up);
    go(&mut s, c);
    s
}

/// HP the first enemy has lost since it had `h`.
fn lost(sim: &Sim, h: i32) -> i32 {
    h - hp(sim, e0(sim))
}

fn base_cost(c: CardId, up: u8) -> i32 {
    let s = solo(c, up);
    cost(&s, find(&s, PileType::Hand, c))
}

// ------------------------------------------------------------------ orbs

#[test]
fn defect_starts_with_three_empty_orb_slots() {
    let s = solo(DEF, 0);
    assert_eq!(cap(&s), 3);
    assert!(orbs(&s).is_empty());
}

#[test]
fn lightning_orb_passive_3_evoke_8() {
    let mut s = solo(DEF, 0);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    end_turns(&mut s, 1);
    assert_eq!(lost(&s, h), 3);
    evoke_next(&mut s);
    assert_eq!(lost(&s, h), 3 + 8);
    assert!(orbs(&s).is_empty());
}

#[test]
fn lightning_orb_picks_a_random_target_unless_given_one() {
    let mut s = start("DF", &of(DEF, 5), &[], &[DUMMY, DUMMY]);
    chan(&mut s, L);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    let n = counter(&s, Stream::CombatTargets);
    passive(&mut s, 0, Some(b));
    assert_eq!(counter(&s, Stream::CombatTargets), n, "an explicit target draws nothing");
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (0, 3));
    passive(&mut s, 0, None);
    assert_eq!(counter(&s, Stream::CombatTargets), n + 1);
    assert_eq!((ha - hp(&s, a)) + (hb - hp(&s, b)), 6);
}

#[test]
fn lightning_orb_is_unpowered_damage() {
    let mut s = solo(DEF, 0);
    let h = hp(&s, e0(&s));
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 2);
    chan(&mut s, L);
    passive(&mut s, 0, None);
    assert_eq!(lost(&s, h), 3);
}

#[test]
fn frost_orb_passive_2_evoke_5() {
    let mut s = solo(DEF, 0);
    chan(&mut s, F);
    passive(&mut s, 0, None);
    assert_eq!(block(&s, P), 2);
    evoke_next(&mut s);
    assert_eq!(block(&s, P), 2 + 5);
    assert!(orbs(&s).is_empty());
}

#[test]
fn frost_orb_triggers_before_the_enemy_turn() {
    let mut s = start("DF", &of(DEF, 5), &[], &[MonsterId::SingleAttackMoveMonster]);
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), h - 1);
    chan(&mut s, F);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), h - 1, "2 block from the Frost passive absorbs the 1 damage hit");
}

#[test]
fn dark_orb_grows_by_6_each_turn_and_hits_the_weakest_enemy() {
    let mut s = start("DF", &of(DEF, 5), &[], &[DUMMY, MonsterId::TenHpMonster]);
    chan(&mut s, D);
    assert_eq!(orb_value(&s, 0), Dec::from_i32(6));
    end_turns(&mut s, 1);
    assert_eq!(orb_value(&s, 0), Dec::from_i32(12));
    let (dummy, ten) = (enemy(&s, 0), enemy(&s, 1));
    let h = hp(&s, dummy);
    evoke_next(&mut s);
    assert!(s.g.is_dead(ten), "12 damage to the lowest-HP enemy");
    assert_eq!(hp(&s, dummy), h);
}

#[test]
fn dark_orb_focus_changes_the_passive_not_the_stored_evoke_value() {
    let mut s = solo(DEF, 0);
    let h = hp(&s, e0(&s));
    apply_power(&mut s, P, PowerId::FocusPower, 2);
    chan(&mut s, D);
    passive(&mut s, 0, None);
    assert_eq!(orb_value(&s, 0), Dec::from_i32(6 + 8));
    apply_power(&mut s, P, PowerId::FocusPower, 10);
    evoke_next(&mut s);
    assert_eq!(lost(&s, h), 14);
}

#[test]
fn glass_orb_hits_everyone_and_decays() {
    let mut s = start("DF", &of(DEF, 5), &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    chan(&mut s, G);
    end_turns(&mut s, 1);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (4, 4));
    assert_eq!(orb_value(&s, 0), Dec::from_i32(3));
    end_turns(&mut s, 1);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (7, 7));
    // Evoke: twice the current passive value (2).
    evoke_next(&mut s);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (11, 11));
}

#[test]
fn glass_orb_stops_at_zero_but_focus_keeps_it_alive() {
    let mut s = solo(DEF, 0);
    let h = hp(&s, e0(&s));
    chan(&mut s, G);
    for _ in 0..6 {
        passive(&mut s, 0, None);
    }
    assert_eq!(lost(&s, h), 4 + 3 + 2 + 1);
    assert_eq!(orb_value(&s, 0), Dec::ZERO);
    apply_power(&mut s, P, PowerId::FocusPower, 2);
    passive(&mut s, 0, None);
    assert_eq!(lost(&s, h), 10 + 2);
    evoke_next(&mut s);
    assert_eq!(lost(&s, h), 12 + 4);
}

#[test]
fn plasma_orb_gives_energy_at_turn_start_and_2_on_evoke() {
    let mut s = solo(DEF, 0);
    chan(&mut s, PL);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3 + 1);
    apply_power(&mut s, P, PowerId::FocusPower, 3);
    evoke_next(&mut s);
    assert_eq!(en(&s), 4 + 2, "Plasma ignores Focus");
}

#[test]
fn channeling_into_a_full_queue_evokes_the_first_orb() {
    let mut s = solo(DEF, 0);
    let h = hp(&s, e0(&s));
    for o in [L, F, F] {
        chan(&mut s, o);
    }
    assert_eq!(orbs(&s), vec![L, F, F]);
    chan(&mut s, D);
    assert_eq!(orbs(&s), vec![F, F, D]);
    assert_eq!(lost(&s, h), 8);
}

// ------------------------------------------------------------------ potions

fn with_potion(potion: PotionId) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("POT", CharacterId::Defect);
    spec.deck = Some(of(DEF, 5));
    spec.relics = Some(Vec::new());
    spec.potions = vec![potion];
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, &[DUMMY]);
    s
}

#[test]
fn essence_of_darkness_fills_every_slot_with_dark() {
    let mut s = with_potion(PotionId::EssenceOfDarkness);
    chan(&mut s, F);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(orbs(&s), vec![D, D, D]);
    assert_eq!(block(&s, P), 5, "the Frost orb was pushed out and evoked");
    assert!(s.g.player.potions[0].is_none());
}

#[test]
fn focus_potion_gives_2_focus() {
    let mut s = with_potion(PotionId::FocusPotion);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(power(&s, P, PowerId::FocusPower), 2);
}

#[test]
fn potion_of_capacity_adds_2_slots() {
    let mut s = with_potion(PotionId::PotionOfCapacity);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(cap(&s), 5);
}

// ------------------------------------------------------------------ relics

#[test]
fn cracked_core_channels_lightning_on_turn_1_only() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::CrackedCore], &[DUMMY]);
    assert_eq!(orbs(&s), vec![L]);
    end_turns(&mut s, 1);
    assert_eq!(orbs(&s), vec![L]);
}

#[test]
fn data_disk_gives_1_focus_each_combat() {
    let s = start("DF", &of(DEF, 5), &[RelicId::DataDisk], &[DUMMY]);
    assert_eq!(power(&s, P, PowerId::FocusPower), 1);
}

#[test]
fn emotion_chip_triggers_passives_after_losing_hp() {
    let run = |relics: &[RelicId], monster: MonsterId| {
        let mut s = start("DF", &of(DEF, 5), relics, &[monster]);
        let h = hp(&s, e0(&s));
        chan(&mut s, L);
        end_turns(&mut s, 1);
        let after_one = lost(&s, h);
        end_turns(&mut s, 1);
        (after_one, lost(&s, h))
    };
    // Hit for 1 every enemy turn: the Lightning passive fires at each turn end and again at each turn start.
    assert_eq!(run(&[RelicId::EmotionChip], MonsterId::SingleAttackMoveMonster), (3 + 3, 12));
    assert_eq!(run(&[], MonsterId::SingleAttackMoveMonster), (3, 6));
    assert_eq!(run(&[RelicId::EmotionChip], DUMMY), (3, 6), "no HP lost, no trigger");
}

#[test]
fn emotion_chip_ignores_fully_blocked_hits() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::EmotionChip], &[MonsterId::SingleAttackMoveMonster]);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    go(&mut s, DEF);
    end_turns(&mut s, 1);
    assert_eq!(lost(&s, h), 3);
}

#[test]
fn gold_plated_cables_doubles_the_first_orbs_passive() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::GoldPlatedCables], &[DUMMY]);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    chan(&mut s, L);
    end_turns(&mut s, 1);
    assert_eq!(lost(&s, h), 3 * 2 + 3);
}

#[test]
fn metronome_deals_30_to_all_on_the_7th_channel() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::Metronome], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    for _ in 0..6 {
        chan(&mut s, F);
    }
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (0, 0));
    chan(&mut s, F);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (30, 30));
    chan(&mut s, F);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (30, 30), "only once per combat");
}

#[test]
fn power_cell_moves_two_free_cards_to_the_opening_hand() {
    let mut deck = of(DEF, 8);
    deck.push((CardId::Claw, 0));
    deck.push((CardId::BeamCell, 0));
    let s = start("DF", &deck, &[RelicId::PowerCell], &[DUMMY]);
    assert_eq!(hand_ids(&s).len(), 7);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Claw), 1);
    assert_eq!(count_in(&s, PileType::Hand, CardId::BeamCell), 1);
    // The two free cards were added first (bottom of the hand = leftmost).
    assert!(hand_ids(&s)[..2].iter().all(|c| matches!(c, CardId::Claw | CardId::BeamCell)));
}

#[test]
fn power_cell_shuffles_with_the_card_selection_stream() {
    let mut deck = of(DEF, 6);
    deck.extend(of(CardId::Claw, 4));
    let mut g = game("DF", CharacterId::Defect, &deck, &[RelicId::PowerCell]);
    let n = counter(&g, Stream::CombatCardSelection);
    fight(&mut g, &[DUMMY]);
    // Fisher-Yates over the 4 free cards: 3 draws.
    assert_eq!(counter(&g, Stream::CombatCardSelection), n + 3);
    assert!(count_in(&g, PileType::Hand, CardId::Claw) >= 2);
}

#[test]
fn runic_capacitor_adds_3_slots() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::RunicCapacitor], &[DUMMY]);
    assert_eq!(cap(&s), 6);
    end_turns(&mut s, 1);
    assert_eq!(cap(&s), 6);
}

#[test]
fn symbiotic_virus_channels_dark_on_turn_1() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::SymbioticVirus], &[DUMMY]);
    assert_eq!(orbs(&s), vec![D]);
    end_turns(&mut s, 1);
    assert_eq!(orbs(&s), vec![D]);
    assert_eq!(orb_value(&s, 0), Dec::from_i32(12));
}

// ------------------------------------------------------------------ powers

#[test]
fn focus_power_adds_to_orb_values_and_floors_at_zero() {
    let mut s = solo(DEF, 0);
    let h = hp(&s, e0(&s));
    apply_power(&mut s, P, PowerId::FocusPower, 2);
    chan(&mut s, L);
    chan(&mut s, F);
    passive(&mut s, 0, None);
    assert_eq!(lost(&s, h), 5);
    passive(&mut s, 1, None);
    assert_eq!(block(&s, P), 4);
    evoke_next(&mut s);
    assert_eq!(lost(&s, h), 5 + 10);
    apply_power(&mut s, P, PowerId::FocusPower, -9);
    assert_eq!(power(&s, P, PowerId::FocusPower), -7);
    passive(&mut s, 0, None);
    assert_eq!(block(&s, P), 4, "2 - 7 floors at 0");
}

#[test]
fn biased_cognition_gives_focus_then_drains_1_per_turn() {
    for (up, focus) in [(0, 4), (1, 5)] {
        let mut s = played(CardId::BiasedCognition, up);
        assert_eq!(power(&s, P, PowerId::FocusPower), focus);
        assert_eq!(power(&s, P, PowerId::BiasedCognitionPower), 1);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, PowerId::FocusPower), focus - 1);
        end_turns(&mut s, 2);
        assert_eq!(power(&s, P, PowerId::FocusPower), focus - 3);
    }
}

#[test]
fn consuming_shadow_channels_dark_and_evokes_the_last_orb_each_turn() {
    for (up, n) in [(0, 2), (1, 3)] {
        let mut s = played(CardId::ConsumingShadow, up);
        let h = hp(&s, e0(&s));
        assert_eq!(orbs(&s), vec![D; n]);
        assert_eq!(power(&s, P, PowerId::ConsumingShadowPower), 1);
        end_turns(&mut s, 1);
        // Passives first (6 -> 12), then the rightmost orb is evoked.
        assert_eq!(lost(&s, h), 12);
        assert_eq!(orbs(&s), vec![D; n - 1]);
    }
}

#[test]
fn consuming_shadow_power_does_nothing_without_orbs() {
    let mut s = solo(DEF, 0);
    apply_by_player(&mut s, P, PowerId::ConsumingShadowPower, 2);
    end_turns(&mut s, 1);
    chan(&mut s, L);
    chan(&mut s, F);
    chan(&mut s, F);
    end_turns(&mut s, 1);
    assert_eq!(orbs(&s), vec![L], "amount 2 evokes the two rightmost orbs");
}

#[test]
fn coolant_blocks_per_distinct_orb_type_at_turn_start() {
    for (up, per) in [(0, 2), (1, 3)] {
        let mut s = played(CardId::Coolant, up);
        assert_eq!(power(&s, P, PowerId::CoolantPower), per);
        chan(&mut s, L);
        chan(&mut s, D);
        chan(&mut s, D);
        end_turns(&mut s, 1);
        assert_eq!(block(&s, P), 2 * per);
    }
}

#[test]
fn creative_ai_adds_a_power_card_each_turn() {
    assert_eq!(base_cost(CardId::CreativeAi, 0), 3);
    assert_eq!(base_cost(CardId::CreativeAi, 1), 2);
    let mut s = played(CardId::CreativeAi, 0);
    assert_eq!(power(&s, P, PowerId::CreativeAiPower), 1);
    let n = counter(&s, Stream::CombatCardGeneration);
    end_turns(&mut s, 1);
    assert!(counter(&s, Stream::CombatCardGeneration) > n);
    let hand = s.g.combat().hand.clone();
    // Creative AI itself is a Power and left the deck, so 4 Defends are drawn plus the generated card.
    assert_eq!(hand.len(), 5);
    let generated: Vec<CardUid> = hand.into_iter().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(generated.len(), 1);
    assert_eq!(s.g.card(generated[0]).ty(), CardType::Power);
    assert_eq!(s.g.card(generated[0]).def().pool, Some(CardPoolId::DefectCardPool));
    // Added before the hand draw: it is the first card of the hand.
    assert_eq!(s.g.combat().hand[0], generated[0]);
}

#[test]
fn echo_form_replays_the_first_card_each_turn() {
    assert_eq!(base_cost(CardId::EchoForm, 0), 3);
    let s0 = solo(CardId::EchoForm, 0);
    assert!(card::has_keyword(&s0.g, find(&s0, PileType::Hand, CardId::EchoForm), Keywords::ETHEREAL));
    let s1 = solo(CardId::EchoForm, 1);
    assert!(!card::has_keyword(&s1.g, find(&s1, PileType::Hand, CardId::EchoForm), Keywords::ETHEREAL));

    let mut s = hand_of(&[(CardId::EchoForm, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)]);
    go(&mut s, CardId::EchoForm);
    assert_eq!(power(&s, P, PowerId::EchoFormPower), 1);
    let h = hp(&s, e0(&s));
    // Echo Form was itself the first card of this turn, so nothing is doubled yet.
    go(&mut s, STRIKE);
    assert_eq!(lost(&s, h), 6);
    end_turns(&mut s, 1);
    energy(&mut s, 20);
    let h = hp(&s, e0(&s));
    go(&mut s, STRIKE);
    assert_eq!(lost(&s, h), 12);
    go(&mut s, STRIKE);
    assert_eq!(lost(&s, h), 18);
}

#[test]
fn echo_form_power_amount_is_the_number_of_doubled_cards() {
    let mut s = hand_of(&of(STRIKE, 5));
    apply_by_player(&mut s, P, PowerId::EchoFormPower, 2);
    let h = hp(&s, e0(&s));
    go(&mut s, STRIKE);
    go(&mut s, STRIKE);
    go(&mut s, STRIKE);
    assert_eq!(lost(&s, h), 12 + 12 + 6);
}

#[test]
fn feral_returns_the_first_free_attack_to_hand() {
    assert_eq!(base_cost(CardId::Feral, 0), 2);
    assert_eq!(base_cost(CardId::Feral, 1), 1);
    let mut s = hand_of(&[(CardId::Feral, 0), (CardId::Claw, 0), (CardId::Claw, 0), (STRIKE, 0), (DEF, 0)]);
    go(&mut s, CardId::Feral);
    assert_eq!(power(&s, P, PowerId::FeralPower), 1);
    go(&mut s, STRIKE);
    assert_eq!(count_in(&s, PileType::Discard, STRIKE), 1, "a 1-cost attack is not returned");
    go(&mut s, CardId::Claw);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Claw), 2);
    assert_eq!(s.g.card(s.g.combat().hand[0]).id, CardId::Claw, "returned to the top of the hand");
    go(&mut s, CardId::Claw);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Claw), 1, "only once per turn");
    end_turns(&mut s, 1);
    go(&mut s, CardId::Claw);
    assert_eq!(count_in(&s, PileType::Discard, CardId::Claw), 0, "the counter resets each turn");
}

#[test]
fn feral_power_counts_free_attacks_already_played_this_turn() {
    let mut s = hand_of(&[(CardId::Feral, 0), (CardId::Claw, 0), (CardId::Claw, 0), (STRIKE, 0), (DEF, 0)]);
    go(&mut s, CardId::Claw);
    go(&mut s, CardId::Feral);
    go(&mut s, CardId::Claw);
    assert_eq!(count_in(&s, PileType::Discard, CardId::Claw), 2);
}

#[test]
fn free_power_power_makes_the_next_power_free() {
    let mut s = hand_of(&[(CardId::Synthesis, 0), (CardId::Defragment, 0), (CardId::Loop, 0), (STRIKE, 0), (DEF, 0)]);
    go(&mut s, CardId::Synthesis);
    assert_eq!(power(&s, P, PowerId::FreePowerPower), 1);
    let (defrag, lp, strike) = (find(&s, PileType::Hand, CardId::Defragment), find(&s, PileType::Hand, CardId::Loop), find(&s, PileType::Hand, STRIKE));
    assert_eq!((cost(&s, defrag), cost(&s, lp), cost(&s, strike)), (0, 0, 1));
    let e = en(&s);
    go(&mut s, CardId::Defragment);
    assert_eq!(en(&s), e);
    assert_eq!(power(&s, P, PowerId::FreePowerPower), 0);
    assert_eq!(cost(&s, lp), 1);
}

#[test]
fn hailstorm_hits_all_enemies_if_a_frost_orb_is_present() {
    for (up, dmg) in [(0, 6), (1, 8)] {
        let mut s = start("DF", &[(CardId::Hailstorm, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Hailstorm);
        assert_eq!(power(&s, P, PowerId::HailstormPower), dmg);
        end_turns(&mut s, 1);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (0, 0), "no Frost orb, no hail");
        chan(&mut s, F);
        end_turns(&mut s, 1);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
}

#[test]
fn iteration_draws_on_the_first_status_drawn_each_turn() {
    for (up, n) in [(0u8, 2usize), (1, 3)] {
        let mut deck = of(DEF, 12);
        deck.push((CardId::Iteration, up));
        let mut s = start("DF", &deck, &[], &[DUMMY]);
        let c = give(&mut s, CardId::Iteration, up);
        let idx = s.g.combat().hand.iter().position(|x| *x == c).unwrap() as u8;
        s.step(Action::PlayCard { hand: idx, target: None });
        assert_eq!(power(&s, P, PowerId::IterationPower), n as i32);
        let before = hand_ids(&s).len();
        put(&mut s, CardId::Dazed, PileType::Draw);
        s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
        assert_eq!(hand_ids(&s).len(), before + 1 + n);
        let before = hand_ids(&s).len();
        put(&mut s, CardId::Dazed, PileType::Draw);
        s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
        assert_eq!(hand_ids(&s).len(), before + 1, "only the first Status of the turn");
    }
}

#[test]
fn lightning_rod_blocks_and_channels_lightning_for_two_turns() {
    for (up, blk) in [(0, 4), (1, 7)] {
        let mut s = played(CardId::LightningRod, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(power(&s, P, PowerId::LightningRodPower), 2);
        end_turns(&mut s, 1);
        assert_eq!(orbs(&s), vec![L]);
        assert_eq!(power(&s, P, PowerId::LightningRodPower), 1);
        end_turns(&mut s, 1);
        assert_eq!(orbs(&s), vec![L, L]);
        assert_eq!(power(&s, P, PowerId::LightningRodPower), 0);
        end_turns(&mut s, 1);
        assert_eq!(orbs(&s), vec![L, L]);
    }
}

#[test]
fn loop_triggers_the_first_orb_at_turn_start() {
    for (up, n) in [(0, 1), (1, 2)] {
        let mut s = played(CardId::Loop, up);
        assert_eq!(power(&s, P, PowerId::LoopPower), n);
        let h = hp(&s, e0(&s));
        chan(&mut s, L);
        chan(&mut s, F);
        end_turns(&mut s, 1);
        assert_eq!(lost(&s, h), 3 + 3 * n);
    }
}

#[test]
fn machine_learning_draws_an_extra_card_each_turn() {
    let mut deck = of(DEF, 12);
    deck.push((CardId::MachineLearning, 0));
    let mut s = start("DF", &deck, &[], &[DUMMY]);
    let c = give(&mut s, CardId::MachineLearning, 0);
    assert!(!card::has_keyword(&s.g, c, Keywords::INNATE));
    let idx = s.g.combat().hand.iter().position(|x| *x == c).unwrap() as u8;
    s.step(Action::PlayCard { hand: idx, target: None });
    assert_eq!(power(&s, P, PowerId::MachineLearningPower), 1);
    end_turns(&mut s, 1);
    assert_eq!(hand_ids(&s).len(), 6);
    let up = give(&mut s, CardId::MachineLearning, 1);
    assert!(card::has_keyword(&s.g, up, Keywords::INNATE));
}

#[test]
fn signal_boost_plays_the_next_power_twice() {
    assert_eq!(base_cost(CardId::SignalBoost, 0), 1);
    assert_eq!(base_cost(CardId::SignalBoost, 1), 0);
    let mut s = hand_of(&[(CardId::SignalBoost, 0), (CardId::Defragment, 0), (CardId::Defragment, 0), (STRIKE, 0), (DEF, 0)]);
    go(&mut s, CardId::SignalBoost);
    assert_eq!(power(&s, P, PowerId::SignalBoostPower), 1);
    let h = hp(&s, e0(&s));
    go(&mut s, STRIKE);
    assert_eq!(lost(&s, h), 6, "only Powers are replayed");
    assert_eq!(power(&s, P, PowerId::SignalBoostPower), 1);
    go(&mut s, CardId::Defragment);
    assert_eq!(power(&s, P, PowerId::FocusPower), 2);
    assert_eq!(power(&s, P, PowerId::SignalBoostPower), 0);
    go(&mut s, CardId::Defragment);
    assert_eq!(power(&s, P, PowerId::FocusPower), 3);
}

#[test]
fn smokestack_hits_all_enemies_when_a_status_is_generated() {
    for (up, dmg) in [(0, 5), (1, 7)] {
        let mut s = start("DF", &[(CardId::Smokestack, up), (CardId::BoostAway, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Smokestack);
        assert_eq!(power(&s, P, PowerId::SmokestackPower), dmg);
        go(&mut s, CardId::BoostAway);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
        give(&mut s, DEF, 0);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg), "non-Status cards do nothing");
        // A Status not created by the player (creator == null) does nothing either.
        s.with_cx(|cx| {
            let c = combat::create_card(cx.g, CardId::Dazed);
            CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Discard, false, CardPilePosition::Bottom).map(|_| ())
        });
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
}

#[test]
fn spinner_channels_glass_each_turn() {
    let mut s = played(CardId::Spinner, 0);
    assert_eq!(power(&s, P, PowerId::SpinnerPower), 1);
    assert!(orbs(&s).is_empty());
    end_turns(&mut s, 1);
    assert_eq!(orbs(&s), vec![G]);
    end_turns(&mut s, 1);
    assert_eq!(orbs(&s), vec![G, G]);
    // Upgraded: also channels one immediately.
    let s = played(CardId::Spinner, 1);
    assert_eq!(orbs(&s), vec![G]);
    assert_eq!(power(&s, P, PowerId::SpinnerPower), 1);
}

#[test]
fn storm_channels_lightning_when_a_power_is_played() {
    for (up, n) in [(0, 1usize), (1, 2)] {
        let mut s = hand_of(&[(CardId::Storm, up), (CardId::Defragment, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)]);
        go(&mut s, CardId::Storm);
        assert_eq!(power(&s, P, PowerId::StormPower), n as i32);
        assert!(orbs(&s).is_empty(), "Storm does not trigger on itself");
        go(&mut s, STRIKE);
        assert!(orbs(&s).is_empty());
        go(&mut s, CardId::Defragment);
        assert_eq!(orbs(&s), vec![L; n]);
    }
}

#[test]
fn subroutine_gives_energy_when_a_power_is_played() {
    assert_eq!(base_cost(CardId::Subroutine, 0), 1);
    assert_eq!(base_cost(CardId::Subroutine, 1), 0);
    let mut s = hand_of(&[(CardId::Subroutine, 0), (CardId::Defragment, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, CardId::Subroutine);
    assert_eq!(power(&s, P, PowerId::SubroutinePower), 1);
    let e = en(&s);
    go(&mut s, STRIKE);
    assert_eq!(en(&s), e - 1);
    go(&mut s, CardId::Defragment);
    assert_eq!(en(&s), e - 1 - 1 + 1);
}

#[test]
fn thunder_hits_the_targets_of_evoked_lightning() {
    for (up, dmg) in [(0, 6), (1, 8)] {
        let mut s = played(CardId::Thunder, up);
        assert_eq!(power(&s, P, PowerId::ThunderPower), dmg);
        let h = hp(&s, e0(&s));
        chan(&mut s, L);
        chan(&mut s, F);
        passive(&mut s, 0, None);
        assert_eq!(lost(&s, h), 3, "passives are not evokes");
        evoke_next(&mut s);
        assert_eq!(lost(&s, h), 3 + 8 + dmg);
        evoke_next(&mut s);
        assert_eq!(lost(&s, h), 3 + 8 + dmg, "Frost evokes do nothing");
    }
}

#[test]
fn thunder_skips_targets_the_evoke_killed() {
    let mut s = start("DF", &of(DEF, 5), &[], &[MonsterId::OneHpMonster, DUMMY]);
    apply_by_player(&mut s, P, PowerId::ThunderPower, 6);
    let dummy = enemy(&s, 1);
    let h = hp(&s, dummy);
    let one = enemy(&s, 0);
    chan(&mut s, L);
    passive(&mut s, 0, Some(one));
    assert!(s.g.is_dead(one));
    evoke_next(&mut s);
    assert_eq!(h - hp(&s, dummy), 8 + 6);
}

#[test]
fn trash_to_treasure_channels_a_random_orb_per_status_generated() {
    let s0 = solo(CardId::TrashToTreasure, 0);
    assert!(!card::has_keyword(&s0.g, find(&s0, PileType::Hand, CardId::TrashToTreasure), Keywords::INNATE));
    let s1 = solo(CardId::TrashToTreasure, 1);
    assert!(card::has_keyword(&s1.g, find(&s1, PileType::Hand, CardId::TrashToTreasure), Keywords::INNATE));

    let mut s = hand_of(&[(CardId::TrashToTreasure, 0), (CardId::FightThrough, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, CardId::TrashToTreasure);
    assert_eq!(power(&s, P, PowerId::TrashToTreasurePower), 1);
    let n = counter(&s, Stream::CombatOrbs);
    go(&mut s, CardId::FightThrough);
    assert_eq!(orbs(&s).len(), 2, "two Wounds, two orbs");
    assert_eq!(counter(&s, Stream::CombatOrbs), n + 2);
}
