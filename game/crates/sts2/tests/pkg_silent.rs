//! Package `silent`: Silent cards, the powers only they use, their relics and potions.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, hook, CardCmd, CardFactory, CardPileCmd, CreatureCmd, Dec, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendSilent;
const STRIKE: CardId = CardId::StrikeSilent;
const SHIV: CardId = CardId::Shiv;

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

/// A fight with 20 energy on turn 1 (so costs never get in the way).
fn start(deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game("SILENT", CharacterId::Silent, deck, relics);
    fight(&mut s, monsters);
    energy(&mut s, 20);
    s
}

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// `card` plus four Defends in hand against one Big Dummy; the draw pile is empty.
fn solo(c: CardId, up: u8) -> Sim {
    start(&[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
}

/// Five Defends in hand, five more in the draw pile, one Big Dummy.
fn big() -> Sim {
    start(&of(DEF, 10), &[], &[DUMMY])
}

/// Two Strikes and three Defends in hand, nothing else.
fn mixed() -> Sim {
    start(&[(STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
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

fn top_of_draw(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add(cx, c, PileType::Draw, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn draw(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CardPileCmd::draw(cx, PlayerId::P0, Dec::from_i32(n), false).map(|_| ()));
}

fn discard_from_hand(sim: &mut Sim, id: CardId) {
    let c = find(sim, PileType::Hand, id);
    sim.with_cx(|cx| CardCmd::discard(cx, c));
}

fn gain_block(sim: &mut Sim, c: CreatureId, n: i32) {
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, c, Dec::from_i32(n), ValueProp::UNPOWERED, None).map(|_| ()));
}

/// Applies a power with the player as applier.
fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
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

/// Gives `c` to a `big` hand, plays it and returns the sim.
fn played_big(c: CardId, up: u8) -> Sim {
    let mut s = big();
    give(&mut s, c, up);
    go(&mut s, c);
    s
}

fn cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost(&sim.g, c)
}

fn counter(sim: &Sim, s: Stream) -> i32 {
    sim.g.rngs[s as usize].counter()
}

/// `Hook.ModifyDamage` for a powered attack of `base` from `dealer` with an optional card source.
fn modified(sim: &Sim, base: i32, target: CreatureId, dealer: Option<CreatureId>, card: Option<CardUid>) -> Dec {
    hook::modify_damage(&sim.g, Some(target), dealer, Dec::from_i32(base), ValueProp::MOVE, card, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0
}

fn quarters(n: i32) -> Dec {
    Dec::from_i32(n) / Dec::from_i32(4)
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

fn hand_len(sim: &Sim) -> usize {
    sim.g.combat().pcs[0].hand.len()
}

fn has_kw(sim: &Sim, c: CardUid, k: Keywords) -> bool {
    card::has_keyword(&sim.g, c, k)
}

fn upgraded(sim: &Sim, pile: PileType, id: CardId) -> usize {
    sim.g.combat().pcs[0].pile(pile).iter().filter(|c| sim.g.card(**c).id == id && sim.g.card(**c).is_upgraded()).count()
}

// ------------------------------------------------------------------ powers

#[test]
fn accuracy_power_adds_damage_to_shivs_only() {
    let mut s = mixed();
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::AccuracyPower, 4);
    let shiv = give(&mut s, SHIV, 0);
    let strike = find(&s, PileType::Hand, STRIKE);
    assert_eq!(modified(&s, 4, e, Some(P), Some(shiv)), Dec::from_i32(8));
    assert_eq!(modified(&s, 6, e, Some(P), Some(strike)), Dec::from_i32(6));
    assert_eq!(modified(&s, 4, e, Some(P), None), Dec::from_i32(4));
    // Not when someone else deals the damage.
    assert_eq!(modified(&s, 4, P, Some(e), Some(shiv)), Dec::from_i32(4));
    // Additive before Weak's x0.75: (5 + 4) * 0.75.
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    assert_eq!(modified(&s, 5, e, Some(P), Some(shiv)), quarters(27));
}

#[test]
fn afterimage_power_gives_block_per_card_played() {
    let mut s = mixed();
    apply_by_player(&mut s, P, PowerId::AfterimagePower, 1);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 7);
    // The amount is captured when the play starts; unpowered block ignores Frail.
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    apply_by_player(&mut s, P, PowerId::AfterimagePower, 2);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 10);
}

#[test]
fn blur_power_keeps_block_for_one_turn() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::BlurPower, 1);
    gain_block(&mut s, P, 7);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 7);
    assert_eq!(power(&s, P, PowerId::BlurPower), 0);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn blur_power_stacks_turns() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::BlurPower, 2);
    gain_block(&mut s, P, 7);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::BlurPower), 1);
    end_turns(&mut s, 1);
    assert_eq!((block(&s, P), power(&s, P, PowerId::BlurPower)), (7, 0));
}

#[test]
fn burst_power_replays_the_next_skill() {
    let mut s = mixed();
    let e = e0(&s);
    let h = hp(&s, e);
    apply_by_player(&mut s, P, PowerId::BurstPower, 1);
    // Attacks are not doubled and do not use it up.
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6);
    assert_eq!(power(&s, P, PowerId::BurstPower), 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 10);
    assert_eq!(power(&s, P, PowerId::BurstPower), 0);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 15);
}

#[test]
fn burst_power_is_removed_at_turn_end() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::BurstPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::BurstPower), 0);
}

#[test]
fn corrosive_wave_power_poisons_on_draw_until_turn_end() {
    let mut s = start(&of(DEF, 10), &[], &[DUMMY, DUMMY]);
    apply_by_player(&mut s, P, PowerId::CorrosiveWavePower, 2);
    draw(&mut s, 2);
    for i in 0..2 {
        assert_eq!(power(&s, enemy(&s, i), PowerId::PoisonPower), 4);
    }
    let h = hp(&s, e0(&s));
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::CorrosiveWavePower), 0);
    // Poison ticked once (4) and the turn-2 hand draw added nothing.
    assert_eq!(h - hp(&s, e0(&s)), 4);
    assert_eq!(power(&s, e0(&s), PowerId::PoisonPower), 3);
}

#[test]
fn double_damage_power_doubles_card_attacks() {
    let mut s = start(&[(STRIKE, 0), (STRIKE, 0), (CardId::Neutralize, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::DoubleDamagePower, 1);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 12);
    // Not without a card source.
    assert_eq!(modified(&s, 10, e, Some(P), None), Dec::from_i32(10));
    // With Weak: 3 * 0.75 * 2 = 4.5, truncated when dealt.
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::Neutralize);
    assert_eq!(h - hp(&s, e), 4);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DoubleDamagePower), 0);
}

#[test]
fn envenom_power_poisons_on_unblocked_attack_damage() {
    let mut s = mixed();
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::EnvenomPower, 2);
    go(&mut s, STRIKE);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 2);
    // Fully blocked: nothing.
    gain_block(&mut s, e, 50);
    go(&mut s, STRIKE);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 2);
}

#[test]
fn flanking_power_multiplies_damage_from_others() {
    let mut s = big();
    let e = e0(&s);
    apply_by_player(&mut s, e, PowerId::FlankingPower, 2);
    // The applier's own attacks are unaffected.
    assert_eq!(modified(&s, 10, e, Some(P), None), Dec::from_i32(10));
    assert_eq!(modified(&s, 10, e, None, None), Dec::from_i32(20));
    assert_eq!(modified(&s, 10, P, Some(e), None), Dec::from_i32(10));
    // Removed at the end of its owner's turn.
    end_turns(&mut s, 1);
    assert_eq!(power(&s, e, PowerId::FlankingPower), 0);
}

#[test]
fn free_skill_power_makes_the_next_skill_free() {
    let mut s = mixed();
    apply_by_player(&mut s, P, PowerId::FreeSkillPower, 1);
    let d = find(&s, PileType::Hand, DEF);
    let k = find(&s, PileType::Hand, STRIKE);
    assert_eq!((cost(&s, d), cost(&s, k)), (0, 1));
    // An attack neither is free nor uses it up.
    go(&mut s, STRIKE);
    assert_eq!((en(&s), power(&s, P, PowerId::FreeSkillPower)), (19, 1));
    go(&mut s, DEF);
    assert_eq!((en(&s), power(&s, P, PowerId::FreeSkillPower)), (19, 0));
    let d = find(&s, PileType::Hand, DEF);
    assert_eq!(cost(&s, d), 1);
}

#[test]
fn infinite_blades_power_adds_shivs_before_the_hand_draw() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::InfiniteBladesPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(hand_len(&s), 7);
    assert_eq!(&hand_ids(&s)[..2], &[SHIV, SHIV]);
}

#[test]
fn master_planner_power_makes_played_skills_sly() {
    let mut s = mixed();
    apply_by_player(&mut s, P, PowerId::MasterPlannerPower, 1);
    let d = find(&s, PileType::Hand, DEF);
    let k = find(&s, PileType::Hand, STRIKE);
    go(&mut s, DEF);
    go(&mut s, STRIKE);
    assert!(s.g.card(d).keywords.contains(Keywords::SLY));
    assert!(!s.g.card(k).keywords.contains(Keywords::SLY));
}

#[test]
fn nightmare_power_adds_copies_next_turn() {
    let mut s = start(&[(STRIKE, 1), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    let strike = give(&mut s, STRIKE, 1);
    s.with_cx(|cx| {
        let p = PowerCmd::apply(cx, PowerId::NightmarePower, P, Dec::from_i32(3), Some(P), None)?.expect("applied");
        let clone = card::create_clone(cx.g, strike);
        cx.power_mut(p).card = Some(clone);
        Ok(())
    });
    assert_eq!(power(&s, P, PowerId::NightmarePower), 3);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::NightmarePower), 0);
    // Three upgraded copies come first, then the normal draw of five.
    assert_eq!(hand_len(&s), 8);
    assert_eq!(&hand_ids(&s)[..3], &[STRIKE, STRIKE, STRIKE]);
    assert!(s.g.combat().pcs[0].hand[..3].iter().all(|c| s.g.card(*c).is_upgraded()));
}

#[test]
fn noxious_fumes_power_poisons_all_enemies_each_turn() {
    let mut s = start(&of(DEF, 10), &[], &[DUMMY, DUMMY]);
    apply_by_player(&mut s, P, PowerId::NoxiousFumesPower, 2);
    assert_eq!(power(&s, e0(&s), PowerId::PoisonPower), 0);
    end_turns(&mut s, 1);
    for i in 0..2 {
        assert_eq!(power(&s, enemy(&s, i), PowerId::PoisonPower), 2);
    }
    end_turns(&mut s, 1);
    // 2 ticked down to 1, then 2 more.
    assert_eq!(power(&s, e0(&s), PowerId::PoisonPower), 3);
}

#[test]
fn outbreak_power_damages_all_on_every_third_poison() {
    let mut s = start(&of(DEF, 10), &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_by_player(&mut s, P, PowerId::OutbreakPower, 11);
    let outbreak = s.g.get_power(P, PowerId::OutbreakPower).unwrap();
    let shown = |s: &Sim| sts2::core::registry::power_b(PowerId::OutbreakPower).display_amount(&s.g, outbreak);
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    apply_by_player(&mut s, a, PowerId::PoisonPower, 1);
    apply_by_player(&mut s, a, PowerId::PoisonPower, 1);
    // Poison from another source does not count.
    apply_power(&mut s, a, PowerId::PoisonPower, 1);
    assert_eq!((ha - hp(&s, a), shown(&s)), (0, 2));
    apply_by_player(&mut s, b, PowerId::PoisonPower, 1);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (11, 11));
    assert_eq!(shown(&s), 0);
}

#[test]
fn phantom_blades_power_retains_shivs_and_boosts_the_first() {
    let mut s = mixed();
    let e = e0(&s);
    let old = give(&mut s, SHIV, 0);
    apply_by_player(&mut s, P, PowerId::PhantomBladesPower, 9);
    let new = give(&mut s, SHIV, 0);
    let strike = find(&s, PileType::Hand, STRIKE);
    assert!(s.g.card(old).keywords.contains(Keywords::RETAIN));
    assert!(s.g.card(new).keywords.contains(Keywords::RETAIN));
    assert!(!s.g.card(strike).keywords.contains(Keywords::RETAIN));
    assert_eq!(modified(&s, 4, e, Some(P), Some(new)), Dec::from_i32(13));
    assert_eq!(modified(&s, 6, e, Some(P), Some(strike)), Dec::from_i32(6));
    // Only the first Shiv each turn.
    play(&mut s, SHIV, Some(e));
    assert_eq!(modified(&s, 4, e, Some(P), Some(new)), Dec::from_i32(4));
    end_turns(&mut s, 1);
    assert_eq!(modified(&s, 4, e, Some(P), Some(new)), Dec::from_i32(13));
    // The retained Shiv is still in hand.
    assert_eq!(count_in(&s, PileType::Hand, SHIV), 1);
}

#[test]
fn poison_power_ticks_at_turn_start_and_ignores_block() {
    let mut s = big();
    let e = e0(&s);
    apply_by_player(&mut s, e, PowerId::PoisonPower, 5);
    gain_block(&mut s, e, 50);
    let h = hp(&s, e);
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 5);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 4);
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 9);
}

#[test]
fn poison_power_on_the_player_ticks_on_the_players_turn() {
    let mut s = big();
    apply_power(&mut s, P, PowerId::PoisonPower, 3);
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(h - player_hp(&s), 3);
    assert_eq!(power(&s, P, PowerId::PoisonPower), 2);
}

#[test]
fn poison_power_kills() {
    let mut s = start(&of(DEF, 10), &[], &[MonsterId::TenHpMonster]);
    let e = e0(&s);
    apply_by_player(&mut s, e, PowerId::PoisonPower, 12);
    end_turns(&mut s, 1);
    assert_eq!(s.context(), Context::CombatOver { victory: true });
}

#[test]
fn accelerant_power_makes_poison_trigger_extra_times() {
    let mut s = big();
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::AccelerantPower, 1);
    apply_by_player(&mut s, e, PowerId::PoisonPower, 5);
    let h = hp(&s, e);
    end_turns(&mut s, 1);
    // 5 + 4, two stacks lost.
    assert_eq!(h - hp(&s, e), 9);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 3);
    // Never more triggers than stacks: 3 + 2 (then 1 left).
    apply_by_player(&mut s, P, PowerId::AccelerantPower, 5);
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 9 + 3 + 2 + 1);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 0);
}

#[test]
fn serpent_form_power_damages_a_random_enemy_per_card() {
    let mut s = mixed();
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::SerpentFormPower, 4);
    let (h, n) = (hp(&s, e), counter(&s, Stream::CombatTargets));
    go(&mut s, DEF);
    assert_eq!(h - hp(&s, e), 4);
    assert_eq!(counter(&s, Stream::CombatTargets), n + 1);
    // Unpowered: Weak on the player changes nothing.
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    go(&mut s, DEF);
    assert_eq!(h - hp(&s, e), 8);
}

#[test]
fn shadow_step_power_becomes_double_damage_next_turn() {
    let mut s = start(&of(STRIKE, 10), &[], &[DUMMY]);
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::ShadowStepPower, 1);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6);
    end_turns(&mut s, 1);
    assert_eq!((power(&s, P, PowerId::ShadowStepPower), power(&s, P, PowerId::DoubleDamagePower)), (0, 1));
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 18);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DoubleDamagePower), 0);
}

#[test]
fn shadowmeld_power_doubles_block_this_turn() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::ShadowmeldPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 10);
    // Two stacks: x4.
    apply_by_player(&mut s, P, PowerId::ShadowmeldPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 30);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::ShadowmeldPower), 0);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5);
}

#[test]
fn shadowmeld_power_with_frail_truncates_after_multiplying() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::ShadowmeldPower, 1);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    // 5 * 0.75 * 2 = 7.5
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 7);
}

#[test]
fn sneaky_power_only_reacts_to_other_owners_attacks() {
    let mut s = mixed();
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::SneakyPower, 3);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 0);
    // On a creature that is not the card's owner it triggers (the multiplayer case).
    apply_power(&mut s, e, PowerId::SneakyPower, 3);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, e), 3);
    go(&mut s, DEF);
    assert_eq!(block(&s, e), 3);
}

#[test]
fn speedster_power_damages_all_enemies_per_extra_draw() {
    let mut s = start(&of(DEF, 12), &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_by_player(&mut s, P, PowerId::SpeedsterPower, 2);
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    draw(&mut s, 2);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (4, 4));
    // The turn's hand draw does not count.
    end_turns(&mut s, 1);
    assert_eq!(ha - hp(&s, a), 4);
}

#[test]
fn tools_of_the_trade_power_draws_and_discards_one_more() {
    let mut s = start(&of(DEF, 12), &[], &[DUMMY]);
    apply_by_player(&mut s, P, PowerId::ToolsOfTheTradePower, 1);
    end_turns(&mut s, 1);
    assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.cards.len(), req.min, req.max), (6, 1, 1));
    s.step(Action::Select { idx: 0 });
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(hand_len(&s), 5);
    // The five flushed on turn 1 plus the one just discarded.
    assert_eq!(s.g.combat().pcs[0].discard.len(), 6);
}

#[test]
fn tracking_power_multiplies_card_attacks_against_weak_enemies() {
    let mut s = start(&of(STRIKE, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_by_player(&mut s, P, PowerId::TrackingPower, 2);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6);
    apply_by_player(&mut s, e, PowerId::WeakPower, 3);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6 + 12);
    // No card source, no bonus.
    assert_eq!(modified(&s, 10, e, Some(P), None), Dec::from_i32(10));
    // With the player Weak as well: 6 * 0.75 * 2 = 9.
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6 + 12 + 9);
}

#[test]
fn well_laid_plans_power_retains_chosen_cards() {
    let mut s = start(&of(DEF, 10), &[], &[DUMMY]);
    apply_by_player(&mut s, P, PowerId::WellLaidPlansPower, 1);
    let first = s.g.combat().pcs[0].hand[0];
    s.step(Action::EndTurn);
    assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.cards.len(), req.min, req.max), (5, 0, 1));
    s.step(Action::Select { idx: 0 });
    s.step(Action::Confirm);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(hand_len(&s), 6);
    assert!(s.g.combat().pcs[0].hand.contains(&first));
    // Declining retains nothing; the retained card no longer counts as retained next turn.
    s.step(Action::EndTurn);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 6);
    s.step(Action::Confirm);
    assert_eq!(hand_len(&s), 5);
}

#[test]
fn wraith_form_power_loses_dexterity_each_turn() {
    let mut s = big();
    apply_by_player(&mut s, P, PowerId::WraithFormPower, 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 0);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), -1);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), -2);
}

// ------------------------------------------------------------------ relics

#[test]
fn ring_of_the_snake_draws_two_more_on_turn_one() {
    let mut s = start(&of(DEF, 14), &[RelicId::RingOfTheSnake], &[DUMMY]);
    assert_eq!(hand_len(&s), 7);
    end_turns(&mut s, 1);
    assert_eq!(hand_len(&s), 5);
}

#[test]
fn ninja_scroll_gives_three_shivs_on_turn_one() {
    let mut s = start(&of(DEF, 10), &[RelicId::NinjaScroll], &[DUMMY]);
    assert_eq!(hand_len(&s), 8);
    assert_eq!(&hand_ids(&s)[..3], &[SHIV, SHIV, SHIV]);
    end_turns(&mut s, 1);
    assert_eq!(count_in(&s, PileType::Hand, SHIV), 0);
}

#[test]
fn paper_krane_makes_weak_enemies_deal_less() {
    let mut s = start(&of(DEF, 5), &[RelicId::PaperKrane], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::WeakPower, 1);
    // 10 * (0.75 - 0.15)
    assert_eq!(modified(&s, 10, P, Some(e), None), Dec::from_i32(6));
    // The player's own Weak is unchanged.
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    assert_eq!(modified(&s, 10, e, Some(P), None), quarters(30));
    let mut plain = big();
    let e = e0(&plain);
    apply_power(&mut plain, e, PowerId::WeakPower, 1);
    assert_eq!(modified(&plain, 10, P, Some(e), None), quarters(30));
}

#[test]
fn snecko_skull_adds_one_poison_to_the_players_applications() {
    let mut s = start(&of(DEF, 5), &[RelicId::SneckoSkull], &[DUMMY]);
    let e = e0(&s);
    apply_by_player(&mut s, e, PowerId::PoisonPower, 5);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 6);
    apply_power(&mut s, e, PowerId::PoisonPower, 5);
    assert_eq!(power(&s, e, PowerId::PoisonPower), 11);
    // Other powers are untouched.
    apply_by_player(&mut s, e, PowerId::WeakPower, 1);
    assert_eq!(power(&s, e, PowerId::WeakPower), 1);
}

#[test]
fn tingsha_damages_a_random_enemy_per_discard() {
    let mut s = start(&of(DEF, 5), &[RelicId::Tingsha], &[DUMMY]);
    let e = e0(&s);
    let (h, n) = (hp(&s, e), counter(&s, Stream::CombatTargets));
    discard_from_hand(&mut s, DEF);
    assert_eq!(h - hp(&s, e), 3);
    assert_eq!(counter(&s, Stream::CombatTargets), n + 1);
    // Unpowered: Vulnerable does not help. Blocked like any damage.
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    discard_from_hand(&mut s, DEF);
    assert_eq!(h - hp(&s, e), 6);
    gain_block(&mut s, e, 2);
    discard_from_hand(&mut s, DEF);
    assert_eq!(h - hp(&s, e), 7);
    // The end-of-turn flush is not a discard.
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 7);
}

#[test]
fn tough_bandages_gives_block_per_discard() {
    let mut s = start(&of(DEF, 5), &[RelicId::ToughBandages], &[DUMMY]);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    discard_from_hand(&mut s, DEF);
    assert_eq!(block(&s, P), 3);
    discard_from_hand(&mut s, DEF);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn twisted_funnel_poisons_all_enemies_at_combat_start() {
    let mut s = start(&of(DEF, 10), &[RelicId::TwistedFunnel], &[DUMMY, DUMMY]);
    for i in 0..2 {
        assert_eq!(power(&s, enemy(&s, i), PowerId::PoisonPower), 4);
    }
    end_turns(&mut s, 1);
    assert_eq!(power(&s, e0(&s), PowerId::PoisonPower), 3);
}

#[test]
fn helical_dart_grants_its_power_per_shiv_played() {
    let mut s = start(&[(STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::HelicalDart], &[DUMMY]);
    let e = e0(&s);
    give(&mut s, SHIV, 0);
    give(&mut s, SHIV, 0);
    go(&mut s, STRIKE);
    assert_eq!(power(&s, P, PowerId::HelicalDartPower), 0);
    play(&mut s, SHIV, Some(e));
    assert_eq!(power(&s, P, PowerId::HelicalDartPower), 1);
    play(&mut s, SHIV, Some(e));
    assert_eq!(power(&s, P, PowerId::HelicalDartPower), 2);
}

// ------------------------------------------------------------------ potions

fn with_potion(potion: PotionId) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("POT", CharacterId::Silent);
    spec.deck = Some(of(DEF, 5));
    spec.relics = Some(Vec::new());
    spec.potions = vec![potion];
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, &[DUMMY]);
    s
}

#[test]
fn cunning_potion_adds_three_upgraded_shivs() {
    let mut s = with_potion(PotionId::CunningPotion);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(count_in(&s, PileType::Hand, SHIV), 3);
    assert_eq!(upgraded(&s, PileType::Hand, SHIV), 3);
    assert!(s.g.players[0].potions[0].is_none());
}

#[test]
fn ghost_in_a_jar_gives_intangible() {
    let mut s = with_potion(PotionId::GhostInAJar);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(power(&s, P, PowerId::IntangiblePower), 1);
}

#[test]
fn poison_potion_applies_six_poison() {
    let mut s = with_potion(PotionId::PoisonPotion);
    let e = e0(&s);
    s.step(Action::UsePotion { slot: 0, target: Some(e) });
    assert_eq!(power(&s, e, PowerId::PoisonPower), 6);
}

// ------------------------------------------------------------------ cards: attacks

macro_rules! damage_test {
    ($name:ident, $card:ident, $base:expr, $up:expr) => {
        #[test]
        fn $name() {
            assert_eq!(dealt(CardId::$card, 0), $base);
            assert_eq!(dealt(CardId::$card, 1), $up);
        }
    };
}

damage_test!(backstab_damage, Backstab, 11, 15);
damage_test!(slice_damage, Slice, 6, 9);
damage_test!(strike_silent_damage, StrikeSilent, 6, 9);
damage_test!(pinpoint_damage, Pinpoint, 15, 19);

/// Damage of `c` and the amount of `power` it leaves on the enemy / the player.
fn attack_with_power(c: CardId, up: u8, on: fn(&Sim) -> CreatureId, power_id: PowerId) -> (i32, i32) {
    let mut s = solo(c, up);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, c);
    (h - hp(&s, e), power(&s, on(&s), power_id))
}

fn player(_: &Sim) -> CreatureId {
    P
}

#[test]
fn assassinate_damage_then_vulnerable() {
    assert_eq!(attack_with_power(CardId::Assassinate, 0, e0, PowerId::VulnerablePower), (10, 1));
    assert_eq!(attack_with_power(CardId::Assassinate, 1, e0, PowerId::VulnerablePower), (13, 2));
    let s = played(CardId::Assassinate, 0);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Assassinate), 1);
}

#[test]
fn neutralize_damage_and_weak() {
    assert_eq!(attack_with_power(CardId::Neutralize, 0, e0, PowerId::WeakPower), (3, 1));
    assert_eq!(attack_with_power(CardId::Neutralize, 1, e0, PowerId::WeakPower), (4, 2));
}

#[test]
fn sucker_punch_damage_and_weak() {
    assert_eq!(attack_with_power(CardId::SuckerPunch, 0, e0, PowerId::WeakPower), (8, 1));
    assert_eq!(attack_with_power(CardId::SuckerPunch, 1, e0, PowerId::WeakPower), (10, 2));
}

#[test]
fn suppress_damage_and_weak() {
    assert_eq!(attack_with_power(CardId::Suppress, 0, e0, PowerId::WeakPower), (11, 3));
    assert_eq!(attack_with_power(CardId::Suppress, 1, e0, PowerId::WeakPower), (17, 5));
}

#[test]
fn poisoned_stab_damage_and_poison() {
    assert_eq!(attack_with_power(CardId::PoisonedStab, 0, e0, PowerId::PoisonPower), (6, 3));
    assert_eq!(attack_with_power(CardId::PoisonedStab, 1, e0, PowerId::PoisonPower), (8, 4));
}

#[test]
fn strangle_damage_and_strangle_power() {
    assert_eq!(attack_with_power(CardId::Strangle, 0, e0, PowerId::StranglePower), (8, 2));
    assert_eq!(attack_with_power(CardId::Strangle, 1, e0, PowerId::StranglePower), (10, 3));
}

#[test]
fn pounce_damage_and_free_skill() {
    assert_eq!(attack_with_power(CardId::Pounce, 0, player, PowerId::FreeSkillPower), (14, 1));
    assert_eq!(attack_with_power(CardId::Pounce, 1, player, PowerId::FreeSkillPower), (20, 1));
    let s = played(CardId::Pounce, 0);
    let d = find(&s, PileType::Hand, DEF);
    assert_eq!(cost(&s, d), 0);
}

#[test]
fn predator_damage_and_draw_next_turn() {
    assert_eq!(attack_with_power(CardId::Predator, 0, player, PowerId::DrawCardsNextTurnPower), (15, 2));
    assert_eq!(attack_with_power(CardId::Predator, 1, player, PowerId::DrawCardsNextTurnPower), (20, 2));
}

#[test]
fn dash_block_and_damage() {
    assert_eq!(dealt(CardId::Dash, 0), 10);
    assert_eq!(dealt(CardId::Dash, 1), 13);
    assert_eq!(block(&played(CardId::Dash, 0), P), 10);
    assert_eq!(block(&played(CardId::Dash, 1), P), 13);
}

#[test]
fn dagger_spray_hits_all_enemies_twice() {
    for (up, total) in [(0, 8), (1, 12)] {
        let mut s = start(&[(CardId::DaggerSpray, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::DaggerSpray);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (total, total));
    }
}

#[test]
fn dagger_throw_damage_draw_and_discard() {
    for (up, dmg) in [(0, 9), (1, 12)] {
        let mut s = big();
        let e = e0(&s);
        let h = hp(&s, e);
        give(&mut s, CardId::DaggerThrow, up);
        go(&mut s, CardId::DaggerThrow);
        assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
        assert_eq!(s.pending_choice().unwrap().0.cards.len(), 6);
        s.step(Action::Select { idx: 0 });
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(hand_len(&s), 5);
        assert_eq!(count_in(&s, PileType::Discard, DEF), 1);
    }
}

#[test]
fn flick_flack_hits_all_and_is_sly() {
    for (up, dmg) in [(0, 6), (1, 8)] {
        let mut s = start(&[(CardId::FlickFlack, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::FlickFlack);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
    // Discarding it plays it for free.
    let mut s = solo(CardId::FlickFlack, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    discard_from_hand(&mut s, CardId::FlickFlack);
    assert_eq!((h - hp(&s, e), en(&s)), (6, 20));
    assert_eq!(count_in(&s, PileType::Discard, CardId::FlickFlack), 1);
}

#[test]
fn grand_finale_needs_an_empty_draw_pile() {
    assert_eq!(dealt(CardId::GrandFinale, 0), 60);
    assert_eq!(dealt(CardId::GrandFinale, 1), 75);
    let mut s = big();
    let c = give(&mut s, CardId::GrandFinale, 0);
    assert!(!card::can_play(&s.g, c));
    let s = solo(CardId::GrandFinale, 0);
    let c = find(&s, PileType::Hand, CardId::GrandFinale);
    assert!(card::can_play(&s.g, c));
}

#[test]
fn finisher_hits_once_per_attack_played_this_turn() {
    for (up, per) in [(0, 6), (1, 8)] {
        let mut s = start(&[(CardId::Finisher, up), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
        let e = e0(&s);
        go(&mut s, STRIKE);
        go(&mut s, DEF);
        go(&mut s, STRIKE);
        let h = hp(&s, e);
        go(&mut s, CardId::Finisher);
        assert_eq!(h - hp(&s, e), 2 * per);
    }
    // No attacks yet: no hits.
    assert_eq!(dealt(CardId::Finisher, 0), 0);
    // Attacks from earlier turns do not count.
    let mut s = start(&[(CardId::Finisher, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)], &[], &[DUMMY]);
    let e = e0(&s);
    go(&mut s, STRIKE);
    end_turns(&mut s, 1);
    energy(&mut s, 20);
    go(&mut s, STRIKE);
    let h = hp(&s, e);
    go(&mut s, CardId::Finisher);
    assert_eq!(h - hp(&s, e), 6);
}

#[test]
fn flechettes_hits_once_per_skill_in_hand() {
    assert_eq!(dealt(CardId::Flechettes, 0), 4 * 5);
    assert_eq!(dealt(CardId::Flechettes, 1), 4 * 7);
    let mut s = start(&[(CardId::Flechettes, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0)], &[], &[DUMMY]);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Flechettes);
    assert_eq!(h - hp(&s, e), 5);
}

#[test]
fn memento_mori_scales_with_discards_this_turn() {
    assert_eq!(dealt(CardId::MementoMori, 0), 9);
    assert_eq!(dealt(CardId::MementoMori, 1), 11);
    for (up, dmg) in [(0, 9 + 2 * 4), (1, 11 + 2 * 5)] {
        let mut s = solo(CardId::MementoMori, up);
        let e = e0(&s);
        discard_from_hand(&mut s, DEF);
        discard_from_hand(&mut s, DEF);
        let h = hp(&s, e);
        go(&mut s, CardId::MementoMori);
        assert_eq!(h - hp(&s, e), dmg);
    }
    // Last turn's discards do not count (the flush is not a discard either).
    let mut s = start(&of(CardId::MementoMori, 5), &[], &[DUMMY]);
    let e = e0(&s);
    discard_from_hand(&mut s, CardId::MementoMori);
    end_turns(&mut s, 1);
    energy(&mut s, 20);
    let h = hp(&s, e);
    go(&mut s, CardId::MementoMori);
    assert_eq!(h - hp(&s, e), 9);
}

#[test]
fn murder_scales_with_cards_drawn_this_combat() {
    // Five cards drawn on turn 1.
    assert_eq!(dealt(CardId::Murder, 0), 1 + 5);
    assert_eq!(dealt(CardId::Murder, 1), 1 + 5);
    let mut s = big();
    let e = e0(&s);
    let c = give(&mut s, CardId::Murder, 1);
    assert_eq!(cost(&s, c), 2);
    draw(&mut s, 2);
    let h = hp(&s, e);
    go(&mut s, CardId::Murder);
    assert_eq!(h - hp(&s, e), 1 + 7);
}

#[test]
fn precise_cut_loses_damage_per_other_card_in_hand() {
    assert_eq!(dealt(CardId::PreciseCut, 0), 13 - 2 * 4);
    assert_eq!(dealt(CardId::PreciseCut, 1), 16 - 2 * 4);
    let mut s = solo(CardId::PreciseCut, 0);
    let e = e0(&s);
    for _ in 0..4 {
        discard_from_hand(&mut s, DEF);
    }
    let h = hp(&s, e);
    go(&mut s, CardId::PreciseCut);
    assert_eq!(h - hp(&s, e), 13);
}

#[test]
fn skewer_hits_x_times() {
    for (up, per) in [(0, 8), (1, 11)] {
        let mut s = solo(CardId::Skewer, up);
        let e = e0(&s);
        energy(&mut s, 3);
        let h = hp(&s, e);
        go(&mut s, CardId::Skewer);
        assert_eq!((h - hp(&s, e), en(&s)), (3 * per, 0));
    }
}

#[test]
fn ricochet_hits_random_enemies() {
    for (up, hits) in [(0, 4), (1, 5)] {
        let mut s = solo(CardId::Ricochet, up);
        let e = e0(&s);
        let (h, n) = (hp(&s, e), counter(&s, Stream::CombatTargets));
        go(&mut s, CardId::Ricochet);
        assert_eq!(h - hp(&s, e), 3 * hits);
        assert_eq!(counter(&s, Stream::CombatTargets), n + hits);
    }
    // Spread over two enemies, the total is the same.
    let mut s = start(&[(CardId::Ricochet, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
    let total = |s: &Sim| hp(s, enemy(s, 0)) + hp(s, enemy(s, 1));
    let h = total(&s);
    go(&mut s, CardId::Ricochet);
    assert_eq!(h - total(&s), 12);
}

#[test]
fn leading_strike_damage_and_two_shivs() {
    assert_eq!(dealt(CardId::LeadingStrike, 0), 3);
    assert_eq!(dealt(CardId::LeadingStrike, 1), 6);
    assert_eq!(count_in(&played(CardId::LeadingStrike, 0), PileType::Hand, SHIV), 2);
    assert_eq!(count_in(&played(CardId::LeadingStrike, 1), PileType::Hand, SHIV), 2);
}

#[test]
fn pinpoint_costs_less_per_skill_played_this_turn() {
    let mut s = solo(CardId::Pinpoint, 0);
    let c = find(&s, PileType::Hand, CardId::Pinpoint);
    assert_eq!(cost(&s, c), 3);
    go(&mut s, DEF);
    go(&mut s, DEF);
    assert_eq!(cost(&s, c), 1);
    // A copy entering combat now catches up with the skills already played; a clone does not.
    let fresh = give(&mut s, CardId::Pinpoint, 0);
    assert_eq!(cost(&s, fresh), 1);
    let clone = s.with_cx(|cx| {
        let k = card::create_clone(cx.g, fresh);
        CardPileCmd::add_generated_card_to_combat(cx, k, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(k)
    });
    assert_eq!(cost(&s, clone), 1); // inherited through the clone, not re-applied (would be 0)
    go(&mut s, DEF);
    go(&mut s, DEF);
    assert_eq!(cost(&s, c), 0);
    // The discount lasts for the turn.
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, c), 3);
}

#[test]
fn pinpoint_ignores_attacks() {
    let mut s = start(&[(CardId::Pinpoint, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    let c = find(&s, PileType::Hand, CardId::Pinpoint);
    go(&mut s, STRIKE);
    assert_eq!(cost(&s, c), 3);
}

#[test]
fn echoing_slash_repeats_per_kill() {
    for (up, dmg) in [(0, 10), (1, 13)] {
        let mut s = start(&[(CardId::EchoingSlash, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[MonsterId::TenHpMonster, DUMMY, MonsterId::TenHpMonster]);
        let d = enemy(&s, 1);
        let h = hp(&s, d);
        go(&mut s, CardId::EchoingSlash);
        // One hit, plus one more for each of the two kills.
        assert_eq!(h - hp(&s, d), 3 * dmg);
        assert_eq!(s.g.hittable_enemies(), vec![d]);
    }
    assert_eq!(dealt(CardId::EchoingSlash, 0), 10);
}

#[test]
fn the_hunt_marks_a_kill() {
    assert_eq!(dealt(CardId::TheHunt, 0), 10);
    assert_eq!(dealt(CardId::TheHunt, 1), 15);
    assert_eq!(power(&played(CardId::TheHunt, 0), P, PowerId::TheHuntPower), 0);
    let mut s = start(&[(CardId::TheHunt, 0), (CardId::TheHunt, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[MonsterId::TenHpMonster, DUMMY, MonsterId::TenHpMonster]);
    let (a, c) = (enemy(&s, 0), enemy(&s, 2));
    play(&mut s, CardId::TheHunt, Some(a));
    assert!(s.g.is_dead(a));
    assert_eq!(power(&s, P, PowerId::TheHuntPower), 1);
    play(&mut s, CardId::TheHunt, Some(c));
    assert_eq!(power(&s, P, PowerId::TheHuntPower), 2);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::TheHunt), 2);
}

#[test]
fn the_hunt_queues_a_card_reward_in_a_run() {
    let mut s = Sim::new_run("HUNT", CharacterId::Silent, 0);
    // Leave Neow's choice aside and fight in the run's context.
    s.pending = None;
    assert!(s.g.in_run());
    s.start_combat(SandboxCombat::Monsters(vec![MonsterId::TenHpMonster, DUMMY]));
    s.g.run_mut().phase = sts2::core::run::types::Phase::Combat;
    energy(&mut s, 20);
    let e = e0(&s);
    give(&mut s, CardId::TheHunt, 0);
    give(&mut s, CardId::TheHunt, 0);
    let d = enemy(&s, 1);
    play(&mut s, CardId::TheHunt, Some(d));
    assert_eq!(s.g.run().extra_rewards.len(), 0);
    play(&mut s, CardId::TheHunt, Some(e));
    assert_eq!(power(&s, P, PowerId::TheHuntPower), 1);
    let rewards = &s.g.run().extra_rewards;
    assert_eq!(rewards.len(), 1);
    match &rewards[0].1 {
        sts2::core::run::types::Reward::Card(r) => assert_eq!(r.option_count, 3),
        other => panic!("expected a card reward, got {other:?}"),
    }
}

// ------------------------------------------------------------------ cards: powers

fn self_power_after(c: CardId, up: u8, id: PowerId) -> i32 {
    power(&played(c, up), P, id)
}

macro_rules! power_card_test {
    ($name:ident, $card:ident, $power:ident, $base:expr, $up:expr) => {
        #[test]
        fn $name() {
            assert_eq!(self_power_after(CardId::$card, 0, PowerId::$power), $base);
            assert_eq!(self_power_after(CardId::$card, 1, PowerId::$power), $up);
        }
    };
}

power_card_test!(accelerant_applies_its_power, Accelerant, AccelerantPower, 1, 2);
power_card_test!(accuracy_applies_its_power, Accuracy, AccuracyPower, 4, 6);
power_card_test!(afterimage_applies_its_power, Afterimage, AfterimagePower, 1, 1);
power_card_test!(anticipate_applies_its_power, Anticipate, AnticipatePower, 2, 3);
power_card_test!(burst_applies_its_power, Burst, BurstPower, 1, 2);
power_card_test!(corrosive_wave_applies_its_power, CorrosiveWave, CorrosiveWavePower, 2, 3);
power_card_test!(envenom_applies_its_power, Envenom, EnvenomPower, 1, 2);
power_card_test!(footwork_applies_dexterity, Footwork, DexterityPower, 2, 3);
power_card_test!(infinite_blades_applies_its_power, InfiniteBlades, InfiniteBladesPower, 1, 1);
power_card_test!(master_planner_applies_its_power, MasterPlanner, MasterPlannerPower, 1, 1);
power_card_test!(noxious_fumes_applies_its_power, NoxiousFumes, NoxiousFumesPower, 2, 3);
power_card_test!(outbreak_applies_its_power, Outbreak, OutbreakPower, 11, 15);
power_card_test!(phantom_blades_applies_its_power, PhantomBlades, PhantomBladesPower, 9, 12);
power_card_test!(serpent_form_applies_its_power, SerpentForm, SerpentFormPower, 4, 6);
power_card_test!(shadowmeld_applies_its_power, Shadowmeld, ShadowmeldPower, 1, 1);
power_card_test!(speedster_applies_its_power, Speedster, SpeedsterPower, 2, 2);
power_card_test!(tools_of_the_trade_applies_its_power, ToolsOfTheTrade, ToolsOfTheTradePower, 1, 1);
power_card_test!(well_laid_plans_applies_its_power, WellLaidPlans, WellLaidPlansPower, 1, 2);

#[test]
fn power_card_costs_and_keywords_follow_the_upgrade() {
    for (c, base, up) in [
        (CardId::MasterPlanner, 2, 1),
        (CardId::Shadowmeld, 1, 0),
        (CardId::ToolsOfTheTrade, 1, 0),
        (CardId::Tracking, 2, 1),
        (CardId::BulletTime, 3, 2),
        (CardId::Mirage, 1, 0),
        (CardId::Nightmare, 3, 2),
        (CardId::ShadowStep, 1, 0),
        (CardId::Murder, 3, 2),
    ] {
        let s = start(&[(c, 0), (c, 1), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
        let h = &s.g.combat().pcs[0].hand;
        let costs: Vec<i32> = h.iter().filter(|u| s.g.card(**u).id == c).map(|u| s.g.card(*u).cost.base).collect();
        let mut sorted = costs.clone();
        sorted.sort();
        assert_eq!(sorted, vec![up, base], "{c:?}");
    }
    for c in [CardId::Afterimage, CardId::InfiniteBlades, CardId::Speedster] {
        let mut s = big();
        let plain = give(&mut s, c, 0);
        let upg = give(&mut s, c, 1);
        assert!(!has_kw(&s, plain, Keywords::INNATE) && has_kw(&s, upg, Keywords::INNATE), "{c:?}");
    }
}

#[test]
fn afterimage_gives_no_block_for_its_own_play() {
    let mut s = solo(CardId::Afterimage, 0);
    go(&mut s, CardId::Afterimage);
    assert_eq!(block(&s, P), 0);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn abrasive_applies_dexterity_and_thorns() {
    for (up, thorns) in [(0, 4), (1, 6)] {
        let s = played(CardId::Abrasive, up);
        assert_eq!((power(&s, P, PowerId::DexterityPower), power(&s, P, PowerId::ThornsPower)), (1, thorns));
    }
}

#[test]
fn wraith_form_applies_intangible_and_its_power() {
    for (up, intangible) in [(0, 2), (1, 3)] {
        let s = played(CardId::WraithForm, up);
        assert_eq!((power(&s, P, PowerId::IntangiblePower), power(&s, P, PowerId::WraithFormPower)), (intangible, 1));
    }
}

#[test]
fn tracking_applies_two_then_one() {
    let mut s = start(&of(CardId::Tracking, 5), &[], &[DUMMY]);
    go(&mut s, CardId::Tracking);
    assert_eq!(power(&s, P, PowerId::TrackingPower), 2);
    go(&mut s, CardId::Tracking);
    assert_eq!(power(&s, P, PowerId::TrackingPower), 3);
    go(&mut s, CardId::Tracking);
    assert_eq!(power(&s, P, PowerId::TrackingPower), 4);
}

#[test]
fn fan_of_knives_applies_its_power_and_adds_shivs() {
    for (up, shivs) in [(0, 4), (1, 5)] {
        let s = played(CardId::FanOfKnives, up);
        assert_eq!(power(&s, P, PowerId::FanOfKnivesPower), 1);
        assert_eq!(count_in(&s, PileType::Hand, SHIV), shivs);
    }
}

#[test]
fn multiplayer_only_cards_are_not_in_the_unlocked_pool() {
    sts2::init();
    let pool = CardFactory::unlocked_cards(CardPoolId::SilentCardPool);
    assert!(!pool.contains(&CardId::Flanking));
    assert!(!pool.contains(&CardId::Sneaky));
    assert!(pool.contains(&CardId::WellLaidPlans));
}

#[test]
fn flanking_and_sneaky_still_apply_their_powers() {
    let s = played(CardId::Flanking, 0);
    assert_eq!(power(&s, e0(&s), PowerId::FlankingPower), 2);
    assert_eq!(self_power_after(CardId::Sneaky, 0, PowerId::SneakyPower), 1);
    assert_eq!(self_power_after(CardId::Sneaky, 1, PowerId::SneakyPower), 2);
}

// ------------------------------------------------------------------ cards: skills

macro_rules! block_test {
    ($name:ident, $card:ident, $base:expr, $up:expr) => {
        #[test]
        fn $name() {
            assert_eq!(block(&played(CardId::$card, 0), P), $base);
            assert_eq!(block(&played(CardId::$card, 1), P), $up);
        }
    };
}


#[test]
fn defend_silent_block() {
    for (up, b) in [(0, 5), (1, 8)] {
        let mut s = start(&vec![(DEF, up); 5], &[], &[DUMMY]);
        go(&mut s, DEF);
        assert_eq!(block(&s, P), b);
    }
}
block_test!(deflect_block, Deflect, 4, 7);
block_test!(untouchable_block, Untouchable, 6, 9);

#[test]
fn untouchable_is_sly() {
    let mut s = solo(CardId::Untouchable, 0);
    discard_from_hand(&mut s, CardId::Untouchable);
    assert_eq!((block(&s, P), en(&s)), (6, 20));
}

#[test]
fn survivor_block_then_discard() {
    for (up, b) in [(0, 8), (1, 11)] {
        let mut s = solo(CardId::Survivor, up);
        go(&mut s, CardId::Survivor);
        assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
        pick_card(&mut s, DEF);
        assert_eq!(block(&s, P), b);
        assert_eq!((hand_len(&s), count_in(&s, PileType::Discard, DEF)), (3, 1));
    }
}

#[test]
fn acrobatics_draws_then_discards_one() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = played_big(CardId::Acrobatics, up);
        assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
        assert_eq!(s.pending_choice().unwrap().0.cards.len(), 5 + n);
        s.step(Action::Select { idx: 0 });
        assert_eq!(hand_len(&s), 5 + n - 1);
        assert_eq!(count_in(&s, PileType::Discard, DEF), 1);
    }
}

#[test]
fn adrenaline_gains_energy_and_draws() {
    for (up, e) in [(0, 1), (1, 2)] {
        let s = played_big(CardId::Adrenaline, up);
        assert_eq!(en(&s), 20 + e);
        assert_eq!(hand_len(&s), 7);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::Adrenaline), 1);
    }
}

#[test]
fn backflip_block_and_draw() {
    for (up, b) in [(0, 5), (1, 8)] {
        let s = played_big(CardId::Backflip, up);
        assert_eq!((block(&s, P), hand_len(&s)), (b, 7));
    }
}

#[test]
fn blade_dance_adds_shivs() {
    for (up, n) in [(0, 3), (1, 4)] {
        let s = played(CardId::BladeDance, up);
        assert_eq!(count_in(&s, PileType::Hand, SHIV), n);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::BladeDance), 1);
    }
}

#[test]
fn blade_of_ink_adds_inky_shivs() {
    for (up, n) in [(0, 2), (1, 3)] {
        let s = played(CardId::BladeOfInk, up);
        let shivs: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id == SHIV).collect();
        assert_eq!(shivs.len(), n);
        for c in shivs {
            let e = s.g.card(c).enchant.as_ref().expect("enchanted");
            assert_eq!((e.id, e.amount), (EnchantmentId::Inky, 1));
        }
    }
}

#[test]
fn blur_block_and_power() {
    for (up, b) in [(0, 5), (1, 8)] {
        let mut s = played_big(CardId::Blur, up);
        assert_eq!((block(&s, P), power(&s, P, PowerId::BlurPower)), (b, 1));
        end_turns(&mut s, 1);
        assert_eq!(block(&s, P), b);
    }
}

#[test]
fn bouncing_flask_poisons_random_enemies() {
    for (up, bounces) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::BouncingFlask, up);
        let e = e0(&s);
        let n = counter(&s, Stream::CombatTargets);
        go(&mut s, CardId::BouncingFlask);
        assert_eq!(power(&s, e, PowerId::PoisonPower), 3 * bounces);
        assert_eq!(counter(&s, Stream::CombatTargets), n + bounces);
    }
}

#[test]
fn bubble_bubble_only_adds_to_existing_poison() {
    assert_eq!(power(&played(CardId::BubbleBubble, 0), enemy(&played(CardId::BubbleBubble, 0), 0), PowerId::PoisonPower), 0);
    for (up, n) in [(0, 9), (1, 12)] {
        let mut s = solo(CardId::BubbleBubble, up);
        let e = e0(&s);
        apply_power(&mut s, e, PowerId::PoisonPower, 1);
        go(&mut s, CardId::BubbleBubble);
        assert_eq!(power(&s, e, PowerId::PoisonPower), 1 + n);
    }
}

#[test]
fn bullet_time_makes_the_hand_free_and_stops_draws() {
    let mut s = solo(CardId::BulletTime, 0);
    let x = give(&mut s, CardId::Malaise, 0);
    let late = find(&s, PileType::Hand, DEF);
    go(&mut s, CardId::BulletTime);
    assert_eq!(en(&s), 17);
    assert_eq!(power(&s, P, PowerId::NoDrawPower), 1);
    assert_eq!(cost(&s, late), 0);
    assert!(s.g.card(x).cost.mods.is_empty());
    // Cards arriving later are not free, and only for this turn.
    let after = give(&mut s, DEF, 0);
    assert_eq!(cost(&s, after), 1);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, late), 1);
}

#[test]
fn calculated_gamble_redraws_the_hand() {
    let mut s = big();
    let old: Vec<CardUid> = s.g.combat().pcs[0].hand.clone();
    give(&mut s, CardId::CalculatedGamble, 0);
    go(&mut s, CardId::CalculatedGamble);
    assert_eq!(hand_len(&s), 5);
    assert!(old.iter().all(|c| s.g.card(*c).pile == PileType::Discard));
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::CalculatedGamble), 1);
    let up = give(&mut s, CardId::CalculatedGamble, 1);
    assert!(has_kw(&s, up, Keywords::RETAIN));
}

#[test]
fn cloak_and_dagger_block_and_shivs() {
    for (up, n) in [(0, 1), (1, 2)] {
        let s = played(CardId::CloakAndDagger, up);
        assert_eq!((block(&s, P), count_in(&s, PileType::Hand, SHIV)), (6, n));
    }
}

#[test]
fn deadly_poison_and_snakebite_apply_poison() {
    for (c, base, up) in [(CardId::DeadlyPoison, 5, 7), (CardId::Snakebite, 7, 10)] {
        for (u, n) in [(0, base), (1, up)] {
            let s = played(c, u);
            assert_eq!(power(&s, e0(&s), PowerId::PoisonPower), n, "{c:?}");
        }
    }
}

#[test]
fn dodge_and_roll_block_now_and_next_turn() {
    for (up, b) in [(0, 4), (1, 6)] {
        let s = played(CardId::DodgeAndRoll, up);
        assert_eq!((block(&s, P), power(&s, P, PowerId::BlockNextTurnPower)), (b, b));
    }
    // The power gets the block actually gained.
    let mut s = solo(CardId::DodgeAndRoll, 0);
    apply_power(&mut s, P, PowerId::DexterityPower, 2);
    go(&mut s, CardId::DodgeAndRoll);
    assert_eq!((block(&s, P), power(&s, P, PowerId::BlockNextTurnPower)), (6, 6));
}

#[test]
fn escape_plan_blocks_if_a_skill_is_drawn() {
    for (up, b) in [(0, 3), (1, 5)] {
        let mut s = big();
        give(&mut s, CardId::EscapePlan, up);
        go(&mut s, CardId::EscapePlan);
        assert_eq!((block(&s, P), hand_len(&s)), (b, 6));
    }
    let mut s = big();
    give(&mut s, CardId::EscapePlan, 0);
    top_of_draw(&mut s, STRIKE);
    go(&mut s, CardId::EscapePlan);
    assert_eq!((block(&s, P), hand_len(&s)), (0, 6));
    // Nothing to draw: no block.
    assert_eq!(block(&played(CardId::EscapePlan, 0), P), 0);
}

#[test]
fn expertise_draws_up_to_a_hand_size() {
    for (up, n) in [(0, 6), (1, 7)] {
        let s = played_big(CardId::Expertise, up);
        assert_eq!(hand_len(&s), n);
    }
    // Already at or above the size: draws nothing.
    let mut s = start(&of(DEF, 12), &[], &[DUMMY]);
    draw(&mut s, 2);
    give(&mut s, CardId::Expertise, 0);
    go(&mut s, CardId::Expertise);
    assert_eq!(hand_len(&s), 7);
}

#[test]
fn expose_strips_block_and_artifact_then_applies_vulnerable() {
    for (up, v) in [(0, 2), (1, 3)] {
        let mut s = solo(CardId::Expose, up);
        let e = e0(&s);
        gain_block(&mut s, e, 10);
        apply_power(&mut s, e, PowerId::ArtifactPower, 2);
        go(&mut s, CardId::Expose);
        assert_eq!((block(&s, e), power(&s, e, PowerId::ArtifactPower), power(&s, e, PowerId::VulnerablePower)), (0, 0, v));
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::Expose), 1);
    }
}

#[test]
fn hand_trick_block_and_makes_a_skill_sly() {
    for (up, b) in [(0, 7), (1, 10)] {
        let mut s = start(&[(CardId::HandTrick, up), (STRIKE, 0), (DEF, 0), (DEF, 0), (CardId::Untouchable, 0)], &[], &[DUMMY]);
        go(&mut s, CardId::HandTrick);
        assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
        // Skills that are not already Sly: the two Defends.
        let (req, _) = s.pending_choice().unwrap();
        assert_eq!(req.cards.len(), 2);
        assert!(req.cards.iter().all(|c| s.g.card(*c).id == DEF));
        let picked = req.cards[0];
        s.step(Action::Select { idx: 0 });
        assert_eq!(block(&s, P), b);
        assert!(card::is_sly_this_turn(&s.g, picked));
        // Discarding it now plays it.
        s.with_cx(|cx| CardCmd::discard(cx, picked));
        assert_eq!(block(&s, P), b + 5);
    }
}

#[test]
fn haze_poisons_all_enemies_and_is_sly() {
    for (up, n) in [(0, 4), (1, 6)] {
        let mut s = start(&[(CardId::Haze, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        discard_from_hand(&mut s, CardId::Haze);
        for i in 0..2 {
            assert_eq!(power(&s, enemy(&s, i), PowerId::PoisonPower), n);
        }
    }
}

#[test]
fn piercing_wail_applies_its_power_to_all_enemies() {
    for (up, n) in [(0, 6), (1, 8)] {
        let mut s = start(&[(CardId::PiercingWail, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        go(&mut s, CardId::PiercingWail);
        for i in 0..2 {
            assert_eq!(power(&s, enemy(&s, i), PowerId::PiercingWailPower), n);
        }
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::PiercingWail), 1);
    }
}

#[test]
fn scare_weakens_all_enemies() {
    for (up, pile) in [(0, PileType::Exhaust), (1, PileType::Discard)] {
        let mut s = start(&[(CardId::Scare, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        go(&mut s, CardId::Scare);
        for i in 0..2 {
            assert_eq!(power(&s, enemy(&s, i), PowerId::WeakPower), 1);
        }
        assert_eq!(count_in(&s, pile, CardId::Scare), 1);
    }
}

#[test]
fn hidden_daggers_discards_two_for_two_shivs() {
    for up in [0, 1] {
        let mut s = solo(CardId::HiddenDaggers, up);
        go(&mut s, CardId::HiddenDaggers);
        assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
        let (req, _) = s.pending_choice().unwrap();
        assert_eq!((req.min, req.max), (2, 2));
        s.step(Action::Select { idx: 0 });
        s.step(Action::Select { idx: 1 });
        assert_eq!(count_in(&s, PileType::Discard, DEF), 2);
        assert_eq!(count_in(&s, PileType::Hand, SHIV), 2);
        assert_eq!(upgraded(&s, PileType::Hand, SHIV), 2 * up as usize);
    }
}

#[test]
fn knife_trap_replays_exhausted_shivs() {
    for up in [0u8, 1] {
        let mut s = solo(CardId::KnifeTrap, up);
        for _ in 0..3 {
            let c = give(&mut s, SHIV, 0);
            s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
        }
        let trap = find(&s, PileType::Hand, CardId::KnifeTrap);
        assert_eq!(sts2::core::vars::calculate_int(&s.g, trap, Var::CalculatedShivs, None), 3);
        go(&mut s, CardId::KnifeTrap);
        let plays = s.g.card_plays_finished().filter(|(_, p)| s.g.card(p.card).id == SHIV && p.is_auto_play && p.target == Some(e0(&s))).count();
        assert_eq!(plays, 3);
        // Shivs exhaust again; the upgraded trap upgrades them first.
        assert_eq!(count_in(&s, PileType::Exhaust, SHIV), 3);
        assert_eq!(upgraded(&s, PileType::Exhaust, SHIV), 3 * up as usize);
    }
}

#[test]
fn leg_sweep_block_and_weak() {
    for (up, b, w) in [(0, 11, 2), (1, 14, 3)] {
        let s = played(CardId::LegSweep, up);
        assert_eq!((block(&s, P), power(&s, e0(&s), PowerId::WeakPower)), (b, w));
    }
}

#[test]
fn malaise_drains_strength_and_weakens_by_x() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::Malaise, up);
        let e = e0(&s);
        energy(&mut s, 3);
        go(&mut s, CardId::Malaise);
        assert_eq!((power(&s, e, PowerId::StrengthPower), power(&s, e, PowerId::WeakPower), en(&s)), (-n, n, 0));
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::Malaise), 1);
    }
}

#[test]
fn mirage_blocks_for_total_poison_on_living_enemies() {
    let mut s = start(&[(CardId::Mirage, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, a, PowerId::PoisonPower, 3);
    apply_power(&mut s, b, PowerId::PoisonPower, 4);
    // Frail applies to the calculated block: 7 * 0.75 = 5.25.
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, CardId::Mirage);
    assert_eq!(block(&s, P), 5);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Mirage), 1);
    assert_eq!(block(&played(CardId::Mirage, 0), P), 0);
}

#[test]
fn nightmare_copies_a_chosen_card_three_times_next_turn() {
    let mut s = start(&[(CardId::Nightmare, 0), (STRIKE, 1), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Nightmare);
    assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
    pick_card(&mut s, STRIKE);
    assert_eq!(power(&s, P, PowerId::NightmarePower), 3);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
    end_turns(&mut s, 1);
    // Three copies, then the four remaining cards are drawn.
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 4);
    assert_eq!(upgraded(&s, PileType::Hand, STRIKE), 4);
    assert_eq!(hand_len(&s), 7);
    assert_eq!(power(&s, P, PowerId::NightmarePower), 0);
}

#[test]
fn nightmare_twice_keeps_separate_instances() {
    let mut s = start(&[(CardId::Nightmare, 0), (CardId::Nightmare, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Nightmare);
    pick_card(&mut s, STRIKE);
    go(&mut s, CardId::Nightmare);
    pick_card(&mut s, DEF);
    assert_eq!(s.g.get_power_instances(P, PowerId::NightmarePower).len(), 2);
    end_turns(&mut s, 1);
    assert_eq!(&hand_ids(&s)[..6], &[STRIKE, STRIKE, STRIKE, DEF, DEF, DEF]);
}

#[test]
fn prepared_draws_and_discards() {
    for (up, n) in [(0u8, 1usize), (1, 2)] {
        let mut s = played_big(CardId::Prepared, up);
        assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
        assert_eq!(s.pending_choice().unwrap().0.cards.len(), 5 + n);
        for i in 0..n {
            s.step(Action::Select { idx: i as u16 });
        }
        assert_eq!(hand_len(&s), 5);
        assert_eq!(count_in(&s, PileType::Discard, DEF), n);
    }
}

#[test]
fn reflex_draws_and_is_sly() {
    for (up, n) in [(0, 2), (1, 3)] {
        let s = played_big(CardId::Reflex, up);
        assert_eq!(hand_len(&s), 5 + n);
    }
    let mut s = big();
    give(&mut s, CardId::Reflex, 0);
    discard_from_hand(&mut s, CardId::Reflex);
    assert_eq!((hand_len(&s), en(&s)), (7, 20));
}

#[test]
fn tactician_gains_energy_and_is_sly() {
    for (up, e) in [(0, 1), (1, 2)] {
        let s = played(CardId::Tactician, up);
        assert_eq!(en(&s), 20 - 3 + e);
    }
    let mut s = solo(CardId::Tactician, 0);
    discard_from_hand(&mut s, CardId::Tactician);
    assert_eq!(en(&s), 21);
}

#[test]
fn shadow_step_discards_the_hand_and_applies_its_power() {
    let s = played(CardId::ShadowStep, 0);
    assert_eq!(hand_len(&s), 0);
    assert_eq!(s.g.combat().pcs[0].discard.len(), 5);
    assert_eq!(power(&s, P, PowerId::ShadowStepPower), 1);
}

#[test]
fn storm_of_steel_turns_the_hand_into_shivs() {
    for up in [0u8, 1] {
        let s = played(CardId::StormOfSteel, up);
        assert_eq!(count_in(&s, PileType::Discard, DEF), 4);
        assert_eq!((hand_len(&s), count_in(&s, PileType::Hand, SHIV)), (4, 4));
        assert_eq!(upgraded(&s, PileType::Hand, SHIV), 4 * up as usize);
    }
}

#[test]
fn up_my_sleeve_adds_shivs_and_gets_cheaper_each_play() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::UpMySleeve, up);
        let c = find(&s, PileType::Hand, CardId::UpMySleeve);
        assert_eq!(cost(&s, c), 2);
        go(&mut s, CardId::UpMySleeve);
        assert_eq!(count_in(&s, PileType::Hand, SHIV), n);
        assert_eq!((en(&s), cost(&s, c)), (18, 1));
        // The discount lasts for the combat.
        end_turns(&mut s, 2);
        assert_eq!(cost(&s, c), 1);
    }
}
