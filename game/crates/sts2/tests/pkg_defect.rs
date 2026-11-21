//! Package `defect`: Defect cards, their powers, relics and potions, and the five orbs.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, AutoPlayType, CardCmd, CardPileCmd, Dec, OrbCmd, PowerCmd};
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
        cx.combat_mut().pcs[0].energy = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].energy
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
    sim.g.combat().pcs[0].pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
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
        let c = combat::create_card(cx.g, PlayerId::P0, id);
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
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add(cx, c, pile, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
}

fn chan(sim: &mut Sim, id: OrbId) {
    sim.with_cx(|cx| OrbCmd::channel(cx, PlayerId::P0, id));
}

fn orbs(sim: &Sim) -> Vec<OrbId> {
    sim.g.combat().pcs[0].orbs.iter().map(|o| o.id).collect()
}

fn orb_value(sim: &Sim, i: usize) -> Dec {
    sim.g.combat().pcs[0].orbs[i].value
}

fn cap(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].orb_capacity
}

fn passive(sim: &mut Sim, i: usize, target: Option<CreatureId>) {
    let o = sim.g.combat().pcs[0].orbs[i].uid;
    sim.with_cx(|cx| OrbCmd::passive(cx, o, target));
}

fn evoke_next(sim: &mut Sim) {
    sim.with_cx(|cx| OrbCmd::evoke_next(cx, PlayerId::P0, true));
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
    assert!(s.g.players[0].potions[0].is_none());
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
    let hand = s.g.combat().pcs[0].hand.clone();
    // Creative AI itself is a Power and left the deck, so 4 Defends are drawn plus the generated card.
    assert_eq!(hand.len(), 5);
    let generated: Vec<CardUid> = hand.into_iter().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(generated.len(), 1);
    assert_eq!(s.g.card(generated[0]).ty(), CardType::Power);
    assert_eq!(s.g.card(generated[0]).def().pool, Some(CardPoolId::DefectCardPool));
    // Added before the hand draw: it is the first card of the hand.
    assert_eq!(s.g.combat().pcs[0].hand[0], generated[0]);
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
    assert_eq!(s.g.card(s.g.combat().pcs[0].hand[0]).id, CardId::Claw, "returned to the top of the hand");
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
        let idx = s.g.combat().pcs[0].hand.iter().position(|x| *x == c).unwrap() as u8;
        s.step(Action::PlayCard { hand: idx, target: None });
        assert_eq!(power(&s, P, PowerId::IterationPower), n as i32);
        let before = hand_ids(&s).len();
        put(&mut s, CardId::Dazed, PileType::Draw);
        s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
        assert_eq!(hand_ids(&s).len(), before + 1 + n);
        let before = hand_ids(&s).len();
        put(&mut s, CardId::Dazed, PileType::Draw);
        s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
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
    let idx = s.g.combat().pcs[0].hand.iter().position(|x| *x == c).unwrap() as u8;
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
            let c = combat::create_card(cx.g, PlayerId::P0, CardId::Dazed);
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

// ------------------------------------------------------------------ cards: helpers

fn kw(c: CardId, up: u8, k: Keywords) -> bool {
    let s = solo(c, up);
    card::has_keyword(&s.g, find(&s, PileType::Hand, c), k)
}

/// A 10-Defend deck (5 in hand, 5 in the draw pile) with `c` generated into the hand.
fn deep(c: CardId, up: u8) -> Sim {
    let mut s = start("DF", &of(DEF, 10), &[], &[DUMMY]);
    give(&mut s, c, up);
    s
}

fn block_from(c: CardId, up: u8) -> i32 {
    block(&played(c, up), P)
}

// ------------------------------------------------------------------ cards: plain attacks and blocks

#[test]
fn simple_attack_damage() {
    for (c, base, up) in [
        (STRIKE, 6, 9),
        (CardId::AdaptiveStrike, 18, 23),
        (CardId::AllForOne, 10, 14),
        (CardId::BallLightning, 7, 10),
        (CardId::BeamCell, 3, 4),
        (CardId::Claw, 3, 4),
        (CardId::ColdSnap, 6, 9),
        (CardId::CompileDriver, 7, 10),
        (CardId::FocusedStrike, 9, 11),
        (CardId::Ftl, 5, 6),
        (CardId::GoForTheEyes, 3, 4),
        (CardId::GunkUp, 4 * 3, 5 * 3),
        (CardId::Hyperbeam, 28, 36),
        (CardId::IceLance, 19, 24),
        (CardId::MeteorStrike, 24, 30),
        (CardId::MomentumStrike, 10, 13),
        (CardId::Null, 10, 13),
        (CardId::Refract, 9 * 2, 12 * 2),
        (CardId::RocketPunch, 13, 14),
        (CardId::Scrape, 7, 10),
        (CardId::Shatter, 7, 11),
        (CardId::Sunder, 24, 32),
        (CardId::SweepingBeam, 6, 9),
        (CardId::Synthesis, 14, 20),
        (CardId::TeslaCoil, 3, 4),
        (CardId::Uproar, 6 * 2, 8 * 2),
    ] {
        assert_eq!(dealt(c, 0), base, "{c:?}");
        assert_eq!(dealt(c, 1), up, "{c:?}+");
    }
}

#[test]
fn simple_block() {
    for (c, base, up) in [
        (CardId::BoostAway, 6, 9),
        (CardId::BootSequence, 10, 13),
        (CardId::ChargeBattery, 7, 10),
        (CardId::Compact, 6, 7),
        (CardId::FightThrough, 13, 17),
        (CardId::Glacier, 6, 9),
        (CardId::Glasswork, 5, 8),
        (CardId::Hologram, 3, 5),
        (CardId::Leap, 9, 12),
        (CardId::LightningRod, 4, 7),
        (CardId::ShadowShield, 11, 15),
    ] {
        assert_eq!(block_from(c, 0), base, "{c:?}");
        assert_eq!(block_from(c, 1), up, "{c:?}+");
    }
}

#[test]
fn defend_blocks_5_or_8() {
    let mut s = hand_of(&of(DEF, 5));
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5);
    let mut s = hand_of(&[(DEF, 1); 5]);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 8);
}

#[test]
fn attacks_are_powered_and_block_uses_dexterity() {
    let mut s = solo(STRIKE, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    apply_power(&mut s, P, PowerId::StrengthPower, 1);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    go(&mut s, STRIKE);
    assert_eq!(lost(&s, h), 10, "(6 + 1) * 1.5 truncated");
    apply_power(&mut s, P, PowerId::DexterityPower, 2);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5, "(5 + 2) * 0.75 truncated");
}

#[test]
fn upgrade_costs() {
    for (c, base, up) in [
        (CardId::Zap, 1, 0),
        (CardId::Dualcast, 1, 0),
        (CardId::DoubleEnergy, 1, 0),
        (CardId::Quadcast, 1, 0),
        (CardId::WhiteNoise, 1, 0),
        (CardId::AdaptiveStrike, 2, 2),
        (CardId::MeteorStrike, 5, 5),
        (CardId::Buffer, 2, 2),
    ] {
        assert_eq!(base_cost(c, 0), base, "{c:?}");
        assert_eq!(base_cost(c, 1), up, "{c:?}+");
    }
}

#[test]
fn upgrades_that_remove_exhaust() {
    for c in [CardId::Chill, CardId::Fusion, CardId::Hologram, CardId::Hotfix, CardId::Rainbow, CardId::Synchronize, CardId::Voltaic] {
        assert!(kw(c, 0, Keywords::EXHAUST), "{c:?}");
        assert!(!kw(c, 1, Keywords::EXHAUST), "{c:?}+");
    }
    assert!(kw(CardId::BootSequence, 1, Keywords::EXHAUST) && kw(CardId::BootSequence, 0, Keywords::INNATE));
}

#[test]
fn multiplayer_only_cards_are_not_in_the_pool() {
    sts2::init();
    let pool = sts2::core::factory::unlocked_cards(CardPoolId::DefectCardPool);
    assert!(!pool.contains(&CardId::EnergySurge));
    assert!(!pool.contains(&CardId::Ignition));
    assert!(pool.contains(&CardId::Zap));
}

#[test]
fn energy_surge_and_ignition_work_for_the_only_player() {
    for (up, e) in [(0, 2), (1, 3)] {
        let mut s = solo(DEF, 0);
        let c = give(&mut s, CardId::EnergySurge, up);
        let before = en(&s);
        s.with_cx(|cx| CardCmd::auto_play(cx, c, None, AutoPlayType::Default, false));
        assert_eq!(en(&s), before + e);
    }
    let mut s = solo(DEF, 0);
    let c = give(&mut s, CardId::Ignition, 0);
    s.with_cx(|cx| CardCmd::auto_play(cx, c, Some(P), AutoPlayType::Default, false));
    assert_eq!(orbs(&s), vec![PL]);
}

// ------------------------------------------------------------------ cards: A-C

#[test]
fn adaptive_strike_adds_a_free_copy_to_the_discard() {
    for up in [0u8, 1] {
        let mut s = played(CardId::AdaptiveStrike, up);
        let copies: Vec<CardUid> = s.g.combat().pcs[0].discard.iter().copied().filter(|c| s.g.card(*c).id == CardId::AdaptiveStrike).collect();
        assert_eq!(copies.len(), 2, "the played card and its clone");
        let mut costs: Vec<i32> = copies.iter().map(|c| cost(&s, *c)).collect();
        costs.sort();
        assert_eq!(costs, vec![0, 2]);
        assert!(copies.iter().all(|c| s.g.card(*c).upgrade == up));
        // The discount lasts the whole combat.
        end_turns(&mut s, 2);
        let all: Vec<i32> = ALL_PILES.iter().flat_map(|p| s.g.combat().pcs[0].pile(*p).to_vec()).filter(|c| s.g.card(*c).id == CardId::AdaptiveStrike).map(|c| cost(&s, c)).collect();
        assert!(all.contains(&0) && all.contains(&2));
    }
}

#[test]
fn all_for_one_returns_free_non_status_cards_from_the_discard() {
    let mut s = solo(CardId::AllForOne, 0);
    put(&mut s, CardId::Claw, PileType::Discard);
    put(&mut s, CardId::BeamCell, PileType::Discard);
    put(&mut s, STRIKE, PileType::Discard);
    put(&mut s, CardId::Dazed, PileType::Discard);
    put(&mut s, CardId::Tempest, PileType::Discard);
    let z = put(&mut s, CardId::Zap, PileType::Discard);
    s.with_cx(|cx| {
        card::upgrade_internal(cx.g, z);
        Ok(())
    });
    let m = put(&mut s, CardId::MeteorStrike, PileType::Discard);
    s.g.card_mut(m).cost.set_this_combat(0, false);
    go(&mut s, CardId::AllForOne);
    for c in [CardId::Claw, CardId::BeamCell, CardId::Zap, CardId::MeteorStrike] {
        assert_eq!(count_in(&s, PileType::Hand, c), 1, "{c:?}");
    }
    let mut left = pile_ids(&s, PileType::Discard);
    left.sort_by_key(|c| *c as u16);
    let mut want = vec![STRIKE, CardId::Dazed, CardId::Tempest, CardId::AllForOne];
    want.sort_by_key(|c| *c as u16);
    assert_eq!(left, want, "1-cost, Status and X-cost cards stay");
}

#[test]
fn ball_lightning_and_cold_snap_channel() {
    assert_eq!(orbs(&played(CardId::BallLightning, 0)), vec![L]);
    assert_eq!(orbs(&played(CardId::ColdSnap, 0)), vec![F]);
}

#[test]
fn barrage_hits_once_per_orb() {
    for (up, dmg) in [(0, 5), (1, 7)] {
        let mut s = solo(CardId::Barrage, up);
        let h = hp(&s, e0(&s));
        chan(&mut s, F);
        chan(&mut s, F);
        chan(&mut s, D);
        go(&mut s, CardId::Barrage);
        assert_eq!(lost(&s, h), dmg * 3);
    }
    assert_eq!(dealt(CardId::Barrage, 0), 0, "no orbs, no hits");
}

#[test]
fn beam_cell_applies_vulnerable() {
    for (up, v) in [(0, 1), (1, 2)] {
        let s = played(CardId::BeamCell, up);
        assert_eq!(power(&s, e0(&s), PowerId::VulnerablePower), v);
        assert_eq!(base_cost(CardId::BeamCell, up), 0);
    }
}

#[test]
fn status_generating_cards_add_to_the_discard() {
    for (c, status, n) in [
        (CardId::BoostAway, CardId::Dazed, 1),
        (CardId::FightThrough, CardId::Wound, 2),
        (CardId::GunkUp, CardId::Slimed, 1),
        (CardId::Overclock, CardId::Burn, 1),
        (CardId::Turbo, CardId::Void, 1),
    ] {
        let s = played(c, 0);
        assert_eq!(count_in(&s, PileType::Discard, status), n, "{c:?}");
    }
}

#[test]
fn boot_sequence_exhausts() {
    let s = played(CardId::BootSequence, 0);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::BootSequence), 1);
}

#[test]
fn buffer_applies_buffer_power() {
    assert_eq!(power(&played(CardId::Buffer, 0), P, PowerId::BufferPower), 1);
    assert_eq!(power(&played(CardId::Buffer, 1), P, PowerId::BufferPower), 2);
}

#[test]
fn bulk_up_trades_an_orb_slot_for_strength_and_dexterity() {
    for (up, n) in [(0, 2), (1, 3)] {
        let mut s = solo(CardId::BulkUp, up);
        for o in [L, F, D] {
            chan(&mut s, o);
        }
        go(&mut s, CardId::BulkUp);
        assert_eq!(cap(&s), 2);
        assert_eq!(orbs(&s), vec![L, F], "the orb in the removed (last) slot is lost without being evoked");
        assert_eq!(power(&s, P, PowerId::StrengthPower), n);
        assert_eq!(power(&s, P, PowerId::DexterityPower), n);
    }
}

#[test]
fn capacitor_adds_slots_up_to_10() {
    assert_eq!(cap(&played(CardId::Capacitor, 0)), 5);
    assert_eq!(cap(&played(CardId::Capacitor, 1)), 6);
    let mut s = solo(CardId::Capacitor, 1);
    s.with_cx(|cx| OrbCmd::add_slots(cx, PlayerId::P0, 6));
    assert_eq!(cap(&s), 9);
    go(&mut s, CardId::Capacitor);
    assert_eq!(cap(&s), 10);
}

#[test]
fn chaos_channels_random_orbs() {
    for (up, n) in [(0, 1), (1, 2)] {
        let mut s = solo(CardId::Chaos, up);
        let k = counter(&s, Stream::CombatOrbs);
        go(&mut s, CardId::Chaos);
        assert_eq!(orbs(&s).len(), n as usize);
        assert_eq!(counter(&s, Stream::CombatOrbs), k + n);
    }
}

#[test]
fn charge_battery_gives_energy_next_turn() {
    for up in [0, 1] {
        assert_eq!(power(&played(CardId::ChargeBattery, up), P, PowerId::EnergyNextTurnPower), 1);
    }
}

#[test]
fn chill_channels_frost_per_enemy() {
    let mut s = start("DF", &[(CardId::Chill, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
    go(&mut s, CardId::Chill);
    assert_eq!(orbs(&s), vec![F, F]);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Chill), 1);
    assert_eq!(orbs(&played(CardId::Chill, 1)), vec![F]);
}

#[test]
fn claw_buffs_every_claw_in_combat() {
    for (up, base, inc) in [(0u8, 3, 2), (1, 4, 3)] {
        let mut s = hand_of(&[(CardId::Claw, up), (CardId::Claw, up), (DEF, 0), (DEF, 0), (DEF, 0)]);
        let draw_claw = put(&mut s, CardId::Claw, PileType::Draw);
        let h = hp(&s, e0(&s));
        go(&mut s, CardId::Claw);
        assert_eq!(lost(&s, h), base);
        go(&mut s, CardId::Claw);
        assert_eq!(lost(&s, h), base + base + inc);
        // The unupgraded Claw in the draw pile was buffed twice by `Increase` of the played cards.
        assert_eq!(s.g.card(draw_claw).var(Var::Damage), Dec::from_i32(3 + 2 * inc));
        assert_eq!(s.g.card(draw_claw).dec_state, Dec::from_i32(2 * inc));
        // Both played Claws (in the discard) carry the buff as well.
        for c in s.g.combat().pcs[0].discard.clone() {
            assert_eq!(s.g.card(c).var(Var::Damage), Dec::from_i32(base + 2 * inc));
        }
    }
}

#[test]
fn claw_keeps_its_bonus_through_a_downgrade() {
    let mut s = hand_of(&[(CardId::Claw, 1), (CardId::Claw, 1), (DEF, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, CardId::Claw);
    let other = find(&s, PileType::Hand, CardId::Claw);
    assert_eq!(s.g.card(other).var(Var::Damage), Dec::from_i32(4 + 3));
    CardCmd::downgrade(&mut s.g, other);
    assert_eq!(s.g.card(other).var(Var::Damage), Dec::from_i32(3 + 3));
}

#[test]
fn compact_turns_statuses_in_hand_into_fuel() {
    for up in [0u8, 1] {
        let mut s = solo(CardId::Compact, up);
        give(&mut s, CardId::Dazed, 0);
        give(&mut s, CardId::Wound, 0);
        put(&mut s, CardId::Dazed, PileType::Discard);
        go(&mut s, CardId::Compact);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Fuel), 2);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Dazed) + count_in(&s, PileType::Hand, CardId::Wound), 0);
        assert_eq!(count_in(&s, PileType::Discard, CardId::Dazed), 1, "only the hand is compacted");
        let fuel = find(&s, PileType::Hand, CardId::Fuel);
        assert_eq!(s.g.card(fuel).upgrade, up);
    }
}

#[test]
fn compile_driver_draws_per_distinct_orb_type() {
    let mut s = deep(CardId::CompileDriver, 0);
    go(&mut s, CardId::CompileDriver);
    assert_eq!(hand_ids(&s).len(), 5, "no orbs: no draw");
    let mut s = deep(CardId::CompileDriver, 0);
    for o in [L, L, F] {
        chan(&mut s, o);
    }
    go(&mut s, CardId::CompileDriver);
    assert_eq!(hand_ids(&s).len(), 5 + 2);
}

#[test]
fn coolheaded_channels_frost_and_draws() {
    for (up, n) in [(0, 1), (1, 2)] {
        let mut s = deep(CardId::Coolheaded, up);
        go(&mut s, CardId::Coolheaded);
        assert_eq!(orbs(&s), vec![F]);
        assert_eq!(hand_ids(&s).len(), 5 + n);
    }
}

// ------------------------------------------------------------------ cards: D-H

#[test]
fn darkness_channels_dark_and_triggers_every_dark_orb() {
    for (up, times) in [(0, 1), (1, 2)] {
        let mut s = solo(CardId::Darkness, up);
        chan(&mut s, D);
        chan(&mut s, L);
        let h = hp(&s, e0(&s));
        go(&mut s, CardId::Darkness);
        assert_eq!(orbs(&s), vec![D, L, D]);
        assert_eq!(orb_value(&s, 0), Dec::from_i32(6 + 6 * times));
        assert_eq!(orb_value(&s, 2), Dec::from_i32(6 + 6 * times));
        assert_eq!(lost(&s, h), 0, "the Lightning orb is not triggered");
    }
}

#[test]
fn defragment_gives_focus() {
    assert_eq!(power(&played(CardId::Defragment, 0), P, PowerId::FocusPower), 1);
    assert_eq!(power(&played(CardId::Defragment, 1), P, PowerId::FocusPower), 2);
}

#[test]
fn double_energy_doubles_what_is_left() {
    let mut s = solo(CardId::DoubleEnergy, 0);
    energy(&mut s, 4);
    go(&mut s, CardId::DoubleEnergy);
    assert_eq!(en(&s), (4 - 1) * 2);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::DoubleEnergy), 1);
}

#[test]
fn dualcast_evokes_the_first_orb_twice() {
    let mut s = solo(CardId::Dualcast, 0);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    chan(&mut s, F);
    go(&mut s, CardId::Dualcast);
    assert_eq!(lost(&s, h), 16);
    assert_eq!(orbs(&s), vec![F]);
    // Nothing to evoke: still playable, does nothing.
    let mut s = solo(CardId::Dualcast, 0);
    go(&mut s, CardId::Dualcast);
    assert!(orbs(&s).is_empty());
}

#[test]
fn dualcast_dark_orb_hits_twice_for_its_stored_value() {
    let mut s = solo(CardId::Dualcast, 0);
    let h = hp(&s, e0(&s));
    chan(&mut s, D);
    passive(&mut s, 0, None);
    go(&mut s, CardId::Dualcast);
    assert_eq!(lost(&s, h), 24);
}

#[test]
fn flak_cannon_exhausts_statuses_and_hits_once_each() {
    for (up, dmg) in [(0, 8), (1, 11)] {
        let mut s = solo(CardId::FlakCannon, up);
        give(&mut s, CardId::Dazed, 0);
        put(&mut s, CardId::Wound, PileType::Discard);
        put(&mut s, CardId::Burn, PileType::Draw);
        put(&mut s, CardId::Slimed, PileType::Exhaust);
        let h = hp(&s, e0(&s));
        let n = counter(&s, Stream::CombatTargets);
        go(&mut s, CardId::FlakCannon);
        assert_eq!(lost(&s, h), dmg * 3, "the already exhausted Status does not count");
        assert_eq!(pile_ids(&s, PileType::Exhaust).len(), 4);
        assert_eq!(counter(&s, Stream::CombatTargets), n + 3, "one random target per hit");
    }
    assert_eq!(dealt(CardId::FlakCannon, 0), 0);
}

#[test]
fn focused_strike_gives_focus_for_this_turn() {
    for (up, f) in [(0, 1), (1, 2)] {
        let mut s = played(CardId::FocusedStrike, up);
        assert_eq!(power(&s, P, PowerId::FocusPower), f);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, PowerId::FocusPower), 0);
    }
}

#[test]
fn ftl_draws_only_early_in_the_turn() {
    for (up, max) in [(0u8, 3usize), (1, 4)] {
        // FTL as the `max`-th card of the turn (max - 1 finished plays): draws.
        let mut s = deep(CardId::Ftl, up);
        for _ in 0..max - 1 {
            go(&mut s, DEF);
        }
        let before = hand_ids(&s).len();
        go(&mut s, CardId::Ftl);
        assert_eq!(hand_ids(&s).len(), before - 1 + 1, "{max}");
        // One more card first: no draw.
        let mut s = deep(CardId::Ftl, up);
        for _ in 0..max {
            go(&mut s, DEF);
        }
        let before = hand_ids(&s).len();
        go(&mut s, CardId::Ftl);
        assert_eq!(hand_ids(&s).len(), before - 1);
    }
}

#[test]
fn fusion_channels_plasma() {
    let s = played(CardId::Fusion, 0);
    assert_eq!(orbs(&s), vec![PL]);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Fusion), 1);
}

// GeneticAlgorithm is blocked on the table's Block base (0 instead of the C# 1): the first play's block is
// not asserted here; everything derived from `UpdateBlock()` is.
#[test]
fn genetic_algorithm_grows_itself_and_its_deck_copy() {
    for (up, inc) in [(0u8, 3), (1, 4)] {
        let mut s = solo(CardId::GeneticAlgorithm, up);
        let c = find(&s, PileType::Hand, CardId::GeneticAlgorithm);
        let deck = s.g.card(c).deck_version.expect("deck version");
        go(&mut s, CardId::GeneticAlgorithm);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::GeneticAlgorithm), 1);
        assert_eq!(s.g.card(c).var(Var::Block), Dec::from_i32(1 + inc));
        assert_eq!(s.g.card(deck).var(Var::Block), Dec::from_i32(1 + inc));
        assert_eq!(s.g.card(deck).state[0], inc);
        assert_eq!(s.g.card(c).state[0], inc);
    }
}

#[test]
fn genetic_algorithm_recomputes_its_block_when_downgraded() {
    let mut s = solo(CardId::GeneticAlgorithm, 1);
    let c = find(&s, PileType::Hand, CardId::GeneticAlgorithm);
    go(&mut s, CardId::GeneticAlgorithm);
    CardCmd::downgrade(&mut s.g, c);
    assert_eq!(s.g.card(c).var(Var::Block), Dec::from_i32(1 + 4));
    assert_eq!(s.g.card(c).var(Var::Increase), Dec::from_i32(3));
}

#[test]
fn glacier_and_glasswork_and_shadow_shield_channel() {
    assert_eq!(orbs(&played(CardId::Glacier, 0)), vec![F, F]);
    assert_eq!(orbs(&played(CardId::Glasswork, 0)), vec![G]);
    assert_eq!(orbs(&played(CardId::ShadowShield, 0)), vec![D]);
}

#[test]
fn go_for_the_eyes_weakens_only_attackers() {
    let s = played(CardId::GoForTheEyes, 0);
    assert_eq!(power(&s, e0(&s), PowerId::WeakPower), 0, "the Big Dummy does not intend to attack");
    for (up, w) in [(0, 1), (1, 2)] {
        let mut s = start("DF", &[(CardId::GoForTheEyes, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[MonsterId::SingleAttackMoveMonster]);
        go(&mut s, CardId::GoForTheEyes);
        assert_eq!(power(&s, e0(&s), PowerId::WeakPower), w);
    }
}

#[test]
fn helix_drill_hits_once_per_energy_spent_this_turn() {
    for (up, dmg) in [(0, 3), (1, 5)] {
        let mut s = solo(CardId::HelixDrill, up);
        let h = hp(&s, e0(&s));
        go(&mut s, DEF);
        go(&mut s, DEF);
        go(&mut s, CardId::HelixDrill);
        assert_eq!(lost(&s, h), dmg * 2);
    }
    assert_eq!(dealt(CardId::HelixDrill, 0), 0, "nothing spent yet");
    // Energy spent on earlier turns does not count.
    let mut s = solo(CardId::HelixDrill, 0);
    let h = hp(&s, e0(&s));
    go(&mut s, DEF);
    end_turns(&mut s, 1);
    go(&mut s, CardId::HelixDrill);
    assert_eq!(lost(&s, h), 0);
}

#[test]
fn helix_drill_counts_x_costs() {
    let mut s = hand_of(&[(CardId::HelixDrill, 0), (CardId::Tempest, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    energy(&mut s, 3);
    go(&mut s, CardId::Tempest);
    assert_eq!(orbs(&s), vec![L, L, L]);
    let h = hp(&s, e0(&s));
    go(&mut s, CardId::HelixDrill);
    assert_eq!(lost(&s, h), 3 * 3);
}

#[test]
fn hologram_returns_a_chosen_discard_to_hand() {
    let mut s = solo(CardId::Hologram, 0);
    put(&mut s, STRIKE, PileType::Discard);
    put(&mut s, CardId::Zap, PileType::Discard);
    go(&mut s, CardId::Hologram);
    let (req, _) = s.pending_choice().expect("a choice");
    assert_eq!((req.min, req.max, req.pile), (1, 1, PileType::Discard));
    pick_card(&mut s, CardId::Zap);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Zap), 1);
    assert_eq!(count_in(&s, PileType::Discard, STRIKE), 1);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Hologram), 1);
    // A single candidate is taken without asking; an empty discard is fine.
    let mut s = solo(CardId::Hologram, 1);
    put(&mut s, STRIKE, PileType::Discard);
    go(&mut s, CardId::Hologram);
    assert!(s.pending_choice().is_none());
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
    assert_eq!(count_in(&s, PileType::Discard, CardId::Hologram), 1);
    let mut s = solo(CardId::Hologram, 0);
    go(&mut s, CardId::Hologram);
    assert!(s.pending_choice().is_none());
}

#[test]
fn hotfix_gives_2_focus_this_turn() {
    let mut s = played(CardId::Hotfix, 0);
    assert_eq!(power(&s, P, PowerId::FocusPower), 2);
    assert_eq!(base_cost(CardId::Hotfix, 0), 0);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::FocusPower), 0);
}

#[test]
fn hyperbeam_hits_everyone_and_costs_3_focus() {
    let mut s = start("DF", &[(CardId::Hyperbeam, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    go(&mut s, CardId::Hyperbeam);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (28, 28));
    assert_eq!(power(&s, P, PowerId::FocusPower), -3);
    assert_eq!(power(&played(CardId::Hyperbeam, 1), P, PowerId::FocusPower), -3);
}

// ------------------------------------------------------------------ cards: I-R

#[test]
fn ice_lance_channels_3_frost() {
    assert_eq!(orbs(&played(CardId::IceLance, 0)), vec![F, F, F]);
    assert_eq!(base_cost(CardId::IceLance, 0), 3);
}

#[test]
fn meteor_strike_channels_3_plasma() {
    assert_eq!(orbs(&played(CardId::MeteorStrike, 0)), vec![PL, PL, PL]);
}

#[test]
fn modded_adds_a_slot_draws_and_gets_more_expensive() {
    for (up, n) in [(0, 1), (1, 2)] {
        let mut s = deep(CardId::Modded, up);
        let c = find(&s, PileType::Hand, CardId::Modded);
        assert_eq!(cost(&s, c), 0);
        go(&mut s, CardId::Modded);
        assert_eq!(cap(&s), 4);
        assert_eq!(hand_ids(&s).len(), 5 + n);
        assert_eq!(cost(&s, c), 1);
        end_turns(&mut s, 1);
        assert_eq!(cost(&s, c), 1, "for the rest of the combat");
    }
}

#[test]
fn momentum_strike_becomes_free_for_the_combat() {
    let mut s = solo(CardId::MomentumStrike, 0);
    let c = find(&s, PileType::Hand, CardId::MomentumStrike);
    assert_eq!(cost(&s, c), 1);
    go(&mut s, CardId::MomentumStrike);
    assert_eq!(cost(&s, c), 0);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, c), 0);
}

#[test]
fn multi_cast_evokes_the_first_orb_x_times() {
    for (up, x, evokes) in [(0, 2, 2), (1, 2, 3), (0, 0, 0), (1, 0, 1)] {
        let mut s = solo(CardId::MultiCast, up);
        let h = hp(&s, e0(&s));
        chan(&mut s, L);
        chan(&mut s, F);
        energy(&mut s, x);
        go(&mut s, CardId::MultiCast);
        assert_eq!(en(&s), 0);
        assert_eq!(lost(&s, h), 8 * evokes);
        assert_eq!(orbs(&s), if evokes > 0 { vec![F] } else { vec![L, F] });
    }
}

#[test]
fn null_weakens_and_channels_dark() {
    for (up, w) in [(0, 2), (1, 3)] {
        let s = played(CardId::Null, up);
        assert_eq!(power(&s, e0(&s), PowerId::WeakPower), w);
        assert_eq!(orbs(&s), vec![D]);
    }
}

#[test]
fn overclock_draws() {
    for (up, n) in [(0, 2), (1, 3)] {
        let mut s = deep(CardId::Overclock, up);
        go(&mut s, CardId::Overclock);
        assert_eq!(hand_ids(&s).len(), 5 + n);
    }
}

#[test]
fn quadcast_evokes_the_first_orb_four_times() {
    let mut s = solo(CardId::Quadcast, 0);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    chan(&mut s, F);
    go(&mut s, CardId::Quadcast);
    assert_eq!(lost(&s, h), 32);
    assert_eq!(orbs(&s), vec![F]);
    let mut s = solo(CardId::Quadcast, 0);
    go(&mut s, CardId::Quadcast);
    assert!(orbs(&s).is_empty());
}

#[test]
fn rainbow_channels_lightning_frost_dark() {
    let s = played(CardId::Rainbow, 0);
    assert_eq!(orbs(&s), vec![L, F, D]);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Rainbow), 1);
}

#[test]
fn reboot_shuffles_the_hand_into_the_draw_pile_and_redraws() {
    for (up, n) in [(0, 4), (1, 6)] {
        let mut s = deep(CardId::Reboot, up);
        let k = counter(&s, Stream::Shuffle);
        go(&mut s, CardId::Reboot);
        assert_eq!(hand_ids(&s).len(), n);
        assert_eq!(pile_ids(&s, PileType::Draw).len(), 10 - n);
        assert!(counter(&s, Stream::Shuffle) > k);
        assert!(pile_ids(&s, PileType::Discard).is_empty(), "Reboot exhausts: {:?}", pile_ids(&s, PileType::Exhaust));
    }
}

#[test]
fn refract_channels_2_glass() {
    assert_eq!(orbs(&played(CardId::Refract, 0)), vec![G, G]);
}

#[test]
fn rocket_punch_draws_and_becomes_free_when_a_status_is_generated() {
    for (up, n) in [(0, 1), (1, 2)] {
        let mut s = deep(CardId::RocketPunch, up);
        go(&mut s, CardId::RocketPunch);
        assert_eq!(hand_ids(&s).len(), 5 + n);
    }
    let mut s = hand_of(&[(CardId::RocketPunch, 0), (CardId::BoostAway, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    let c = find(&s, PileType::Hand, CardId::RocketPunch);
    assert_eq!(cost(&s, c), 2);
    give(&mut s, DEF, 0);
    assert_eq!(cost(&s, c), 2);
    go(&mut s, CardId::BoostAway);
    assert_eq!(cost(&s, c), 0);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, c), 0, "until played");
    energy(&mut s, 5);
    go(&mut s, CardId::RocketPunch);
    assert_eq!(en(&s), 5);
    assert_eq!(cost(&s, c), 2);
}

// ------------------------------------------------------------------ cards: S-Z

#[test]
fn scavenge_exhausts_a_card_for_energy_next_turn() {
    for (up, e) in [(0, 2), (1, 3)] {
        let mut s = hand_of(&[(CardId::Scavenge, up), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
        go(&mut s, CardId::Scavenge);
        pick_card(&mut s, STRIKE);
        assert_eq!(count_in(&s, PileType::Exhaust, STRIKE), 1);
        assert_eq!(power(&s, P, PowerId::EnergyNextTurnPower), e);
    }
    // With an empty hand the energy is still granted.
    let mut s = hand_of(&[(CardId::Scavenge, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    for _ in 0..4 {
        go(&mut s, DEF);
    }
    go(&mut s, CardId::Scavenge);
    assert!(s.pending_choice().is_none());
    assert_eq!(power(&s, P, PowerId::EnergyNextTurnPower), 2);
}

#[test]
fn scrape_keeps_only_the_free_cards_it_draws() {
    for (up, n) in [(0usize, 4usize), (1, 5)] {
        let mut s = start("DF", &of(DEF, 5), &[], &[DUMMY]);
        // Draw pile, top first: Claw, Defend, Tempest (X), Claw, Defend, Defend.
        for c in [DEF, DEF, CardId::Claw, CardId::Tempest, DEF, CardId::Claw] {
            put(&mut s, c, PileType::Draw);
        }
        give(&mut s, CardId::Scrape, up as u8);
        go(&mut s, CardId::Scrape);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Claw), 2);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Tempest), 0, "X-cost cards are discarded");
        assert_eq!(hand_ids(&s).len(), 5 + 2);
        assert_eq!(pile_ids(&s, PileType::Draw).len(), 6 - n);
        assert_eq!(count_in(&s, PileType::Discard, DEF), n - 3);
    }
}

#[test]
fn shatter_hits_all_and_evokes_every_orb_twice() {
    let mut s = solo(CardId::Shatter, 0);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    chan(&mut s, F);
    go(&mut s, CardId::Shatter);
    assert_eq!(lost(&s, h), 7 + 16);
    assert_eq!(block(&s, P), 10);
    assert!(orbs(&s).is_empty());
}

#[test]
fn skim_draws() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = deep(CardId::Skim, up);
        go(&mut s, CardId::Skim);
        assert_eq!(hand_ids(&s).len(), 5 + n);
    }
}

#[test]
fn sunder_refunds_3_energy_on_a_kill() {
    let mut s = start("DF", &[(CardId::Sunder, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[MonsterId::TenHpMonster, DUMMY]);
    energy(&mut s, 3);
    go(&mut s, CardId::Sunder);
    assert_eq!(en(&s), 3);
    let mut s = solo(CardId::Sunder, 0);
    energy(&mut s, 3);
    go(&mut s, CardId::Sunder);
    assert_eq!(en(&s), 0, "no kill, no refund");
}

#[test]
fn supercritical_and_turbo_give_energy() {
    for (c, base, up) in [(CardId::Supercritical, 4, 6), (CardId::Turbo, 2, 3)] {
        for (u, e) in [(0, base), (1, up)] {
            let mut s = solo(c, u);
            energy(&mut s, 1);
            go(&mut s, c);
            assert_eq!(en(&s), 1 + e, "{c:?}");
        }
    }
}

#[test]
fn sweeping_beam_hits_all_and_draws() {
    let mut s = start("DF", &of(DEF, 10), &[], &[DUMMY, DUMMY]);
    give(&mut s, CardId::SweepingBeam, 0);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    go(&mut s, CardId::SweepingBeam);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (6, 6));
    assert_eq!(hand_ids(&s).len(), 5 + 1);
}

#[test]
fn synchronize_gives_2_focus_per_distinct_orb_type_this_turn() {
    let mut s = solo(CardId::Synchronize, 0);
    for o in [L, F, F] {
        chan(&mut s, o);
    }
    go(&mut s, CardId::Synchronize);
    assert_eq!(power(&s, P, PowerId::FocusPower), 4);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::FocusPower), 0);
    assert_eq!(power(&played(CardId::Synchronize, 0), P, PowerId::FocusPower), 0);
}

#[test]
fn tempest_channels_x_lightning() {
    for (up, x, n) in [(0, 2, 2usize), (1, 2, 3), (1, 0, 1)] {
        let mut s = solo(CardId::Tempest, up);
        energy(&mut s, x);
        go(&mut s, CardId::Tempest);
        assert_eq!(en(&s), 0);
        assert_eq!(orbs(&s), vec![L; n]);
    }
}

#[test]
fn tesla_coil_triggers_lightning_orbs_at_the_target() {
    for (up, dmg, times) in [(0, 3, 1), (1, 4, 2)] {
        let mut s = start("DF", &[(CardId::TeslaCoil, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        for o in [L, F, L] {
            chan(&mut s, o);
        }
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        let n = counter(&s, Stream::CombatTargets);
        let idx = hand_index(&s, CardId::TeslaCoil);
        s.step(Action::PlayCard { hand: idx, target: Some(b) });
        assert_eq!(ha - hp(&s, a), 0);
        assert_eq!(hb - hp(&s, b), dmg + 3 * 2 * times);
        assert_eq!(counter(&s, Stream::CombatTargets), n);
        assert_eq!(block(&s, P), 0, "Frost is not triggered");
    }
}

#[test]
fn uproar_plays_an_attack_from_the_draw_pile() {
    let mut s = solo(CardId::Uproar, 0);
    let h = hp(&s, e0(&s));
    put(&mut s, DEF, PileType::Draw);
    put(&mut s, STRIKE, PileType::Draw);
    put(&mut s, DEF, PileType::Draw);
    let e = en(&s);
    go(&mut s, CardId::Uproar);
    assert_eq!(lost(&s, h), 12 + 6);
    assert_eq!(en(&s), e - 2, "the Strike is played for free");
    assert_eq!(count_in(&s, PileType::Discard, STRIKE), 1);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![DEF, DEF]);
    // No attack in the draw pile: nothing else happens.
    assert_eq!(dealt(CardId::Uproar, 0), 12);
}

#[test]
fn uproar_shuffles_candidates_with_the_shuffle_stream() {
    let mut s = solo(CardId::Uproar, 0);
    for _ in 0..3 {
        put(&mut s, STRIKE, PileType::Draw);
    }
    let n = counter(&s, Stream::Shuffle);
    go(&mut s, CardId::Uproar);
    assert_eq!(counter(&s, Stream::Shuffle), n + 2, "Fisher-Yates over 3 candidates");
    assert_eq!(count_in(&s, PileType::Draw, STRIKE), 2);
}

#[test]
fn voltaic_channels_as_many_lightning_as_channeled_this_combat() {
    let mut s = solo(CardId::Voltaic, 0);
    s.with_cx(|cx| OrbCmd::add_slots(cx, PlayerId::P0, 7));
    chan(&mut s, L);
    chan(&mut s, F);
    chan(&mut s, L);
    evoke_next(&mut s);
    go(&mut s, CardId::Voltaic);
    assert_eq!(orbs(&s), vec![F, L, L, L], "two Lightning were channeled (one already evoked), so two more");
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Voltaic), 1);
    assert!(orbs(&played(CardId::Voltaic, 1)).is_empty());
}

#[test]
fn white_noise_adds_a_free_power_to_the_hand() {
    let mut s = solo(CardId::WhiteNoise, 0);
    let n = counter(&s, Stream::CombatCardGeneration);
    go(&mut s, CardId::WhiteNoise);
    assert!(counter(&s, Stream::CombatCardGeneration) > n);
    let new: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(new.len(), 1);
    assert_eq!(s.g.card(new[0]).ty(), CardType::Power);
    assert_eq!(s.g.card(new[0]).def().pool, Some(CardPoolId::DefectCardPool));
    assert_eq!(cost(&s, new[0]), 0);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, new[0]), s.g.card(new[0]).cost.base, "free this turn only");
}

#[test]
fn zap_channels_lightning() {
    assert_eq!(orbs(&played(CardId::Zap, 0)), vec![L]);
}

// ------------------------------------------------------------------ interactions

#[test]
fn storm_and_subroutine_trigger_once_per_play_of_a_replayed_power() {
    let mut s = hand_of(&[(CardId::SignalBoost, 0), (CardId::Defragment, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    apply_by_player(&mut s, P, PowerId::StormPower, 1);
    apply_by_player(&mut s, P, PowerId::SubroutinePower, 1);
    go(&mut s, CardId::SignalBoost);
    assert!(orbs(&s).is_empty(), "Signal Boost is a Skill");
    let e = en(&s);
    go(&mut s, CardId::Defragment);
    assert_eq!(power(&s, P, PowerId::FocusPower), 2);
    assert_eq!(orbs(&s), vec![L, L]);
    assert_eq!(en(&s), e - 1 + 2);
    assert!(s.g.power(s.g.get_power(P, PowerId::StormPower).unwrap()).cards.is_empty());
}

#[test]
fn storm_uses_the_amount_it_had_when_the_power_card_started() {
    // Playing a second Storm: the first Storm records its amount (1) before the stack grows to 2.
    let mut s = hand_of(&[(CardId::Storm, 0), (CardId::Storm, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, CardId::Storm);
    go(&mut s, CardId::Storm);
    assert_eq!(power(&s, P, PowerId::StormPower), 2);
    assert_eq!(orbs(&s), vec![L]);
}

#[test]
fn loop_and_cables_stack_on_the_first_orb() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::GoldPlatedCables], &[DUMMY]);
    apply_by_player(&mut s, P, PowerId::LoopPower, 1);
    let h = hp(&s, e0(&s));
    chan(&mut s, L);
    end_turns(&mut s, 1);
    assert_eq!(lost(&s, h), 3 * 2 + 3, "two end-of-turn triggers (Cables) and one Loop trigger");
}

#[test]
fn glass_orb_end_of_turn_trigger_is_doubled_by_cables_with_decay_between() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::GoldPlatedCables], &[DUMMY]);
    let h = hp(&s, e0(&s));
    chan(&mut s, G);
    end_turns(&mut s, 1);
    assert_eq!(lost(&s, h), 4 + 3);
}

#[test]
fn plasma_and_cables_give_two_energy() {
    let mut s = start("DF", &of(DEF, 5), &[RelicId::GoldPlatedCables], &[DUMMY]);
    chan(&mut s, PL);
    chan(&mut s, PL);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 3 + 2 + 1);
}

#[test]
fn random_playouts_with_a_defect_deck_terminate() {
    let deck: Vec<(CardId, u8)> = [
        CardId::Zap, CardId::Dualcast, CardId::BallLightning, CardId::ColdSnap, CardId::Glacier, CardId::Darkness, CardId::Chaos, CardId::Tempest,
        CardId::MultiCast, CardId::Hologram, CardId::Scavenge, CardId::Reboot, CardId::Uproar, CardId::FlakCannon, CardId::Compact, CardId::Storm,
        CardId::EchoForm, CardId::CreativeAi, CardId::Feral, CardId::Claw, CardId::Claw, CardId::TrashToTreasure, CardId::BoostAway, CardId::Scrape,
        CardId::ConsumingShadow, CardId::Thunder, CardId::Hailstorm, CardId::Loop, CardId::BulkUp, CardId::Capacitor, CardId::Shatter, CardId::Voltaic,
        CardId::WhiteNoise, CardId::Synthesis, CardId::SignalBoost, CardId::Spinner, CardId::Iteration, CardId::Smokestack, CardId::GeneticAlgorithm,
        CardId::HelixDrill, CardId::Quadcast, CardId::TeslaCoil, CardId::Refract, CardId::AllForOne, CardId::Rainbow, CardId::Sunder,
    ]
    .iter()
    .map(|c| (*c, 0))
    .collect();
    let relics = [RelicId::CrackedCore, RelicId::EmotionChip, RelicId::GoldPlatedCables, RelicId::Metronome, RelicId::PowerCell, RelicId::SymbioticVirus];
    for seed in 0..40u32 {
        let mut s = game(&format!("DFR{seed}"), CharacterId::Defect, &deck, &relics);
        fight(&mut s, &[MonsterId::SingleAttackMoveMonster, MonsterId::TenHpMonster, DUMMY]);
        // The Big Dummy has 9999 HP: stop after a while instead of waiting for a win.
        let mut rng = sts2::core::dotnet::Rng::new(seed);
        let mut steps = 0;
        while (s.in_combat() || s.pending.is_some()) && steps < 400 {
            let acts = s.legal_actions().to_vec();
            assert!(!acts.is_empty(), "no legal actions in {:?}", s.context());
            s.step(acts[rng.next_int(acts.len() as i32) as usize]);
            steps += 1;
        }
    }
}
