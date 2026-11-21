//! Package `necrobinder`: Necrobinder cards, the powers only they use, their relics and potions, and Osty.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, hook, CardCmd, CardPileCmd, CreatureCmd, Dec, OstyCmd, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendNecrobinder;
const STRIKE: CardId = CardId::StrikeNecrobinder;
const DOOM: PowerId = PowerId::DoomPower;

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

/// A fight with 20 energy on turn 1 (so costs never get in the way). No relics unless given: no Osty at start.
fn start(seed: &str, deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game(seed, CharacterId::Necrobinder, deck, relics);
    fight(&mut s, monsters);
    energy(&mut s, 20);
    s
}

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// `card` plus four Defends in hand against one Big Dummy.
fn solo(c: CardId, up: u8) -> Sim {
    start("NB", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
}

/// `card` plus four Defends in hand against one Big Dummy, with an Osty of `osty_hp` HP.
fn with_osty(c: CardId, up: u8, osty_hp: i32) -> Sim {
    let mut s = solo(c, up);
    summon(&mut s, osty_hp);
    s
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

/// Generates a card into a pile through the normal command (hooks included).
fn give_to(sim: &mut Sim, id: CardId, up: u8, pile: PileType) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        for _ in 0..up {
            card::upgrade_internal(cx.g, c);
        }
        CardPileCmd::add_generated_card_to_combat(cx, c, pile, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

fn give(sim: &mut Sim, id: CardId, up: u8) -> CardUid {
    give_to(sim, id, up, PileType::Hand)
}

fn top_of_draw(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add(cx, c, PileType::Draw, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

/// `OstyCmd.Summon` with no source.
fn summon(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| OstyCmd::summon(cx, PlayerId::P0, Dec::from_i32(n), None).map(|_| ()));
}

fn osty(sim: &Sim) -> CreatureId {
    sim.g.osty_of(PlayerId::P0).expect("an Osty")
}

fn max_hp(sim: &Sim, c: CreatureId) -> i32 {
    sim.g.creature(c).max_hp
}

/// The creature loses `n` HP from a source that is neither a card nor a creature.
fn hurt(sim: &mut Sim, c: CreatureId, n: i32) {
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, c, Dec::from_i32(n), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None).map(|_| ()));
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

/// Damage dealt to the Big Dummy by playing `c` with an Osty of `osty_hp` HP out.
fn osty_dealt(c: CardId, up: u8, osty_hp: i32) -> i32 {
    let mut s = with_osty(c, up, osty_hp);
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

fn cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost(&sim.g, c)
}

fn counter(sim: &Sim, s: Stream) -> i32 {
    sim.g.rngs[s as usize].counter()
}

/// `Hook.ModifyDamage` for a powered attack of 10.
fn modified_ten(sim: &Sim, target: CreatureId, dealer: CreatureId, card: Option<CardUid>) -> Dec {
    hook::modify_damage(&sim.g, Some(target), Some(dealer), Dec::from_i32(10), ValueProp::MOVE, card, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

fn kw(sim: &Sim, c: CardUid, k: Keywords) -> bool {
    card::has_keyword(&sim.g, c, k)
}

/// Moves a card to a pile through the normal command.
fn move_to(sim: &mut Sim, c: CardUid, pile: PileType) {
    sim.with_cx(|cx| CardPileCmd::add_to(cx, c, pile).map(|_| ()));
}

// ------------------------------------------------------------------ cards: plain attacks and blocks

#[test]
fn plain_attack_damage() {
    assert_eq!(dealt(CardId::Bury, 0), 52);
    assert_eq!(dealt(CardId::Bury, 1), 63);
    assert_eq!(dealt(CardId::Defile, 0), 13);
    assert_eq!(dealt(CardId::Defile, 1), 17);
    assert_eq!(dealt(CardId::Reap, 0), 27);
    assert_eq!(dealt(CardId::Reap, 1), 33);
    assert_eq!(dealt(STRIKE, 0), 6);
    assert_eq!(dealt(STRIKE, 1), 9);
}

#[test]
fn attacks_truncate_after_vulnerable() {
    // 13 * 1.5 = 19.5 -> 19
    let mut s = solo(CardId::Defile, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::Defile);
    assert_eq!(h - hp(&s, e), 19);
}

#[test]
fn defile_is_ethereal_reap_and_sow_retain() {
    let s = solo(CardId::Defile, 0);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Defile), Keywords::ETHEREAL));
    let s = solo(CardId::Reap, 0);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Reap), Keywords::RETAIN));
    let s = solo(CardId::Sow, 0);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Sow), Keywords::RETAIN));
}

#[test]
fn sow_hits_all_enemies() {
    for (up, dmg) in [(0, 8), (1, 11)] {
        let mut s = start("NB", &[(CardId::Sow, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Sow);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
}

#[test]
fn defend_block_and_frail() {
    assert_eq!(block(&played(DEF, 0), P), 5);
    assert_eq!(block(&played(DEF, 1), P), 8);
    // 5 * 0.75 = 3.75 -> 3
    let mut s = solo(DEF, 0);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 3);
}

#[test]
fn melancholy_block_and_cost_drops_on_any_death() {
    assert_eq!(block(&played(CardId::Melancholy, 0), P), 13);
    assert_eq!(block(&played(CardId::Melancholy, 1), P), 17);
    let mut s = start("NB", &[(CardId::Melancholy, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, MonsterId::TenHpMonster]);
    let m = find(&s, PileType::Hand, CardId::Melancholy);
    assert_eq!(cost(&s, m), 3);
    let t = enemy(&s, 1);
    hurt(&mut s, t, 10);
    assert_eq!(cost(&s, m), 2);
    // Osty dying counts too.
    summon(&mut s, 1);
    let o = osty(&s);
    hurt(&mut s, o, 1);
    assert_eq!(cost(&s, m), 1);
}

#[test]
fn grave_warden_blocks_and_adds_a_soul_to_the_draw_pile() {
    for (up, blk) in [(0, 8), (1, 11)] {
        let s = played(CardId::GraveWarden, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(pile_ids(&s, PileType::Draw), vec![CardId::Soul]);
        // CardPilePosition.Random draws one Shuffle number.
    }
    let mut s = solo(CardId::GraveWarden, 0);
    let before = counter(&s, Stream::Shuffle);
    go(&mut s, CardId::GraveWarden);
    assert_eq!(counter(&s, Stream::Shuffle), before + 1);
}

#[test]
fn delay_blocks_and_gives_energy_next_turn_power() {
    let s = played(CardId::Delay, 0);
    assert_eq!((block(&s, P), power(&s, P, PowerId::EnergyNextTurnPower)), (11, 1));
    let s = played(CardId::Delay, 1);
    assert_eq!((block(&s, P), power(&s, P, PowerId::EnergyNextTurnPower)), (13, 2));
}

#[test]
fn defy_blocks_and_weakens() {
    let s = played(CardId::Defy, 0);
    assert_eq!((block(&s, P), power(&s, e0(&s), PowerId::WeakPower)), (6, 1));
    let s = played(CardId::Defy, 1);
    assert_eq!((block(&s, P), power(&s, e0(&s), PowerId::WeakPower)), (9, 1));
}

#[test]
fn negative_pulse_blocks_and_dooms_all_enemies() {
    for (up, blk, doom) in [(0, 5, 7), (1, 6, 11)] {
        let mut s = start("NB", &[(CardId::NegativePulse, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        go(&mut s, CardId::NegativePulse);
        assert_eq!(block(&s, P), blk);
        assert_eq!((power(&s, enemy(&s, 0), DOOM), power(&s, enemy(&s, 1), DOOM)), (doom, doom));
    }
}

#[test]
fn undeath_blocks_and_adds_a_clone_to_the_discard_pile() {
    for (up, blk) in [(0, 7), (1, 9)] {
        let s = played(CardId::Undeath, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(count_in(&s, PileType::Discard, CardId::Undeath), 2);
        let ups: Vec<u8> = s.g.combat().pcs[0].discard.iter().map(|c| s.g.card(*c).upgrade).collect();
        assert_eq!(ups, vec![up, up]);
        let clone = s.g.combat().pcs[0].discard[0];
        assert!(s.g.card(clone).is_clone());
    }
}

// ------------------------------------------------------------------ cards: summons

#[test]
fn summon_cards_create_osty_with_that_much_hp() {
    for (c, base, upg) in [
        (CardId::Afterlife, 6, 9),
        (CardId::Bodyguard, 5, 7),
        (CardId::Reanimate, 20, 25),
        (CardId::NecroMastery, 5, 8),
        (CardId::PullAggro, 4, 5),
        (CardId::Cleanse, 3, 5),
    ] {
        for (up, n) in [(0, base), (1, upg)] {
            let s = played(c, up);
            let o = osty(&s);
            assert_eq!((hp(&s, o), max_hp(&s, o)), (n, n), "{c:?}+{up}");
            assert!(s.g.creature(o).is_pet);
            assert!(s.g.combat().allies.contains(&o));
        }
    }
}

#[test]
fn summon_with_a_living_osty_raises_max_hp_and_heals_by_the_same_amount() {
    let mut s = with_osty(CardId::Bodyguard, 0, 10);
    let o = osty(&s);
    hurt(&mut s, o, 4);
    go(&mut s, CardId::Bodyguard);
    assert_eq!((hp(&s, o), max_hp(&s, o)), (11, 15));
    assert_eq!(s.g.combat().pcs[0].pets.len(), 1);
}

#[test]
fn summon_revives_a_dead_osty() {
    let mut s = with_osty(CardId::Bodyguard, 0, 3);
    let o = osty(&s);
    hurt(&mut s, o, 3);
    assert!(!s.g.is_osty_alive_of(PlayerId::P0));
    go(&mut s, CardId::Bodyguard);
    assert_eq!(osty(&s), o);
    assert_eq!((hp(&s, o), max_hp(&s, o)), (5, 5));
}

#[test]
fn afterlife_and_reanimate_exhaust() {
    assert_eq!(pile_ids(&played(CardId::Afterlife, 0), PileType::Exhaust), vec![CardId::Afterlife]);
    assert_eq!(pile_ids(&played(CardId::Reanimate, 0), PileType::Exhaust), vec![CardId::Reanimate]);
}

#[test]
fn pull_aggro_blocks() {
    assert_eq!(block(&played(CardId::PullAggro, 0), P), 7);
    assert_eq!(block(&played(CardId::PullAggro, 1), P), 9);
}

#[test]
fn necro_mastery_applies_its_power() {
    assert_eq!(power(&played(CardId::NecroMastery, 0), P, PowerId::NecroMasteryPower), 1);
}

#[test]
fn spur_summons_then_heals_osty() {
    for (up, add, heal) in [(0, 3, 5), (1, 5, 7)] {
        let mut s = with_osty(CardId::Spur, up, 20);
        let o = osty(&s);
        hurt(&mut s, o, 15);
        go(&mut s, CardId::Spur);
        assert_eq!((hp(&s, o), max_hp(&s, o)), (5 + add + heal, 20 + add));
    }
    // Without an Osty the summon creates one at full HP; the heal is capped.
    let s = played(CardId::Spur, 0);
    assert_eq!((hp(&s, osty(&s)), max_hp(&s, osty(&s))), (3, 3));
    let s = solo(CardId::Spur, 0);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Spur), Keywords::RETAIN));
}

#[test]
fn cleanse_exhausts_a_chosen_draw_pile_card() {
    let deck = [(CardId::Cleanse, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut s = start("NB", &deck, &[], &[DUMMY]);
    top_of_draw(&mut s, STRIKE);
    top_of_draw(&mut s, CardId::Bury);
    go(&mut s, CardId::Cleanse);
    assert!(matches!(s.context(), Context::Choice(SelectKind::CombatPile)));
    pick_card(&mut s, CardId::Bury);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Bury]);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![STRIKE]);
    // A single card in the draw pile is taken without asking; an empty one does nothing.
    let mut s = start("NB", &deck, &[], &[DUMMY]);
    top_of_draw(&mut s, STRIKE);
    go(&mut s, CardId::Cleanse);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![STRIKE]);
    let s = played(CardId::Cleanse, 0);
    assert!(pile_ids(&s, PileType::Exhaust).is_empty());
}

#[test]
fn dirge_summons_x_times_and_adds_x_souls() {
    for (up, per) in [(0u8, 3), (1, 4)] {
        let mut s = solo(CardId::Dirge, up);
        energy(&mut s, 3);
        go(&mut s, CardId::Dirge);
        assert_eq!(en(&s), 0);
        let o = osty(&s);
        assert_eq!((hp(&s, o), max_hp(&s, o)), (3 * per, 3 * per));
        assert_eq!(pile_ids(&s, PileType::Draw), vec![CardId::Soul; 3]);
        assert!(s.g.combat().pcs[0].draw.iter().all(|c| s.g.card(*c).upgrade == up));
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Dirge]);
        // Three summons are recorded.
        let n = s.g.history().iter().filter(|e| matches!(e.kind, HistoryKind::Summoned { .. })).count();
        assert_eq!(n, 3);
    }
    // X = 0: nothing happens.
    let mut s = solo(CardId::Dirge, 0);
    energy(&mut s, 0);
    go(&mut s, CardId::Dirge);
    assert!(s.g.osty_of(PlayerId::P0).is_none());
    assert!(pile_ids(&s, PileType::Draw).is_empty());
}

#[test]
fn invoke_summons_and_gives_energy_next_turn() {
    for (up, n) in [(0, 2), (1, 3)] {
        let mut s = played(CardId::Invoke, up);
        assert_eq!(power(&s, P, PowerId::SummonNextTurnPower), n);
        assert_eq!(power(&s, P, PowerId::EnergyNextTurnPower), n);
        assert!(s.g.osty_of(PlayerId::P0).is_none());
        end_turns(&mut s, 1);
        // SummonNextTurnPower.AfterPlayerTurnStart
        assert_eq!(max_hp(&s, osty(&s)), n);
        assert_eq!(power(&s, P, PowerId::SummonNextTurnPower), 0);
    }
}

// ------------------------------------------------------------------ cards: doom

#[test]
fn blight_strike_applies_doom_equal_to_total_damage() {
    for (up, dmg) in [(0, 8), (1, 10)] {
        let s = played(CardId::BlightStrike, up);
        assert_eq!(power(&s, e0(&s), DOOM), dmg);
    }
    // Blocked damage counts (TotalDamage = blocked + unblocked).
    let mut s = solo(CardId::BlightStrike, 0);
    let e = e0(&s);
    gain_block(&mut s, e, 3);
    let h = hp(&s, e);
    go(&mut s, CardId::BlightStrike);
    assert_eq!((h - hp(&s, e), power(&s, e, DOOM)), (5, 8));
    // Vulnerable: 8 * 1.5 = 12.
    let mut s = solo(CardId::BlightStrike, 0);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    go(&mut s, CardId::BlightStrike);
    assert_eq!(power(&s, e, DOOM), 12);
}

#[test]
fn deathbringer_dooms_and_weakens_all_enemies() {
    for (up, doom) in [(0, 21), (1, 26)] {
        let mut s = start("NB", &[(CardId::Deathbringer, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        go(&mut s, CardId::Deathbringer);
        for i in 0..2 {
            assert_eq!((power(&s, enemy(&s, i), DOOM), power(&s, enemy(&s, i), PowerId::WeakPower)), (doom, 1));
        }
    }
}

#[test]
fn scourge_dooms_and_draws() {
    for (up, doom, draw) in [(0, 13, 1), (1, 16, 2)] {
        let mut s = solo(CardId::Scourge, up);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, STRIKE);
        go(&mut s, CardId::Scourge);
        assert_eq!(power(&s, e0(&s), DOOM), doom);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), draw);
    }
}

#[test]
fn no_escape_adds_five_doom_per_ten_already_there() {
    assert_eq!(power(&played(CardId::NoEscape, 0), enemy(&played(CardId::NoEscape, 0), 0), DOOM), 10);
    assert_eq!(power(&played(CardId::NoEscape, 1), enemy(&played(CardId::NoEscape, 1), 0), DOOM), 15);
    // 25 doom: floor(25 / 10) = 2 -> 10 + 5 * 2 = 20.
    let mut s = solo(CardId::NoEscape, 0);
    let e = e0(&s);
    apply_power(&mut s, e, DOOM, 25);
    go(&mut s, CardId::NoEscape);
    assert_eq!(power(&s, e, DOOM), 45);
    let mut s = solo(CardId::NoEscape, 1);
    apply_power(&mut s, e, DOOM, 39);
    go(&mut s, CardId::NoEscape);
    assert_eq!(power(&s, e, DOOM), 39 + 15 + 15);
}

#[test]
fn times_up_deals_damage_equal_to_doom() {
    assert_eq!(dealt(CardId::TimesUp, 0), 0);
    let mut s = solo(CardId::TimesUp, 0);
    let e = e0(&s);
    apply_power(&mut s, e, DOOM, 31);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::TimesUp);
    // 31 * 1.5 = 46.5 -> 46
    assert_eq!(h - hp(&s, e), 46);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::TimesUp]);
    let s = solo(CardId::TimesUp, 1);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::TimesUp), Keywords::RETAIN));
}

#[test]
fn end_of_days_dooms_everything_and_kills_the_doomed_at_once() {
    for (up, doom) in [(0, 29), (1, 37)] {
        let deck = [(CardId::EndOfDays, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
        let mut s = start("NB", &deck, &[], &[DUMMY, MonsterId::TenHpMonster]);
        let (d, t) = (enemy(&s, 0), enemy(&s, 1));
        go(&mut s, CardId::EndOfDays);
        assert_eq!(power(&s, d, DOOM), doom);
        assert!(s.g.is_dead(t));
        assert!(s.g.is_alive(d));
        assert!(s.in_combat());
    }
}

#[test]
fn deaths_door_blocks_three_times_if_doom_was_applied_this_turn() {
    assert_eq!(block(&played(CardId::DeathsDoor, 0), P), 6);
    assert_eq!(block(&played(CardId::DeathsDoor, 1), P), 7);
    let mut s = solo(CardId::DeathsDoor, 0);
    let e = e0(&s);
    apply_by_player(&mut s, e, DOOM, 1);
    go(&mut s, CardId::DeathsDoor);
    assert_eq!(block(&s, P), 18);
    // Doom applied by someone else does not count, nor does doom from an earlier turn.
    let mut s = solo(CardId::DeathsDoor, 0);
    apply_power(&mut s, e, DOOM, 1);
    go(&mut s, CardId::DeathsDoor);
    assert_eq!(block(&s, P), 6);
    let mut s = start("NB", &[(CardId::DeathsDoor, 0)], &[], &[DUMMY]);
    apply_by_player(&mut s, e, DOOM, 1);
    end_turns(&mut s, 1);
    energy(&mut s, 5);
    go(&mut s, CardId::DeathsDoor);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn oblivion_dooms_after_each_later_card_played_this_turn() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::Oblivion, up);
        let e = e0(&s);
        go(&mut s, CardId::Oblivion);
        assert_eq!((power(&s, e, PowerId::OblivionPower), power(&s, e, DOOM)), (n, 0));
        go(&mut s, DEF);
        assert_eq!(power(&s, e, DOOM), n);
        go(&mut s, DEF);
        assert_eq!(power(&s, e, DOOM), 2 * n);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, e, PowerId::OblivionPower), 0);
    }
}

// ------------------------------------------------------------------ cards: Osty attacks

#[test]
fn osty_attacks_deal_damage_only_with_a_living_osty() {
    for (c, base, upg) in [
        (CardId::Poke, 6, 9),
        (CardId::Snap, 7, 10),
        (CardId::Flatten, 12, 16),
        (CardId::Fetch, 3, 6),
        (CardId::RightHandHand, 4, 6),
        (CardId::SicEm, 5, 6),
        (CardId::Rattle, 7, 9),
    ] {
        assert_eq!(osty_dealt(c, 0, 5), base, "{c:?}");
        assert_eq!(osty_dealt(c, 1, 5), upg, "{c:?}+");
        assert_eq!(dealt(c, 0), 0, "{c:?} without Osty");
    }
}

#[test]
fn osty_attacks_are_dealt_by_osty() {
    // Player Strength does not apply; Vulnerable on the target does (6 * 1.5 = 9).
    let mut s = with_osty(CardId::Poke, 0, 5);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::Poke);
    assert_eq!(h - hp(&s, e), 9);
    let attacked = s.g.history().iter().any(|x| matches!(x.kind, HistoryKind::CreatureAttacked { .. }) && x.actor == Some(osty(&s)));
    assert!(attacked);
    // A dead Osty does not attack.
    let mut s = with_osty(CardId::Poke, 0, 5);
    let o = osty(&s);
    hurt(&mut s, o, 5);
    let h = hp(&s, e);
    go(&mut s, CardId::Poke);
    assert_eq!(hp(&s, e), h);
}

#[test]
fn snap_makes_a_chosen_card_retain() {
    let mut s = start("NB", &[(CardId::Snap, 0), (DEF, 0), (STRIKE, 0), (CardId::Reap, 0)], &[], &[DUMMY]);
    summon(&mut s, 1);
    go(&mut s, CardId::Snap);
    // Reap already retains and is not offered.
    let (req, _) = s.pending_choice().expect("choice");
    assert_eq!(req.cards.len(), 2);
    pick_card(&mut s, STRIKE);
    assert!(kw(&s, find(&s, PileType::Hand, STRIKE), Keywords::RETAIN));
    assert!(!kw(&s, find(&s, PileType::Hand, DEF), Keywords::RETAIN));
    // The choice is offered even without Osty.
    let mut s = start("NB", &[(CardId::Snap, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Snap);
    assert!(kw(&s, find(&s, PileType::Hand, DEF), Keywords::RETAIN));
}

#[test]
fn flatten_costs_zero_this_turn_once_osty_has_attacked() {
    let mut s = start("NB", &[(CardId::Flatten, 0), (CardId::Poke, 0), (DEF, 0)], &[], &[DUMMY]);
    summon(&mut s, 3);
    let f = find(&s, PileType::Hand, CardId::Flatten);
    assert_eq!(cost(&s, f), 2);
    go(&mut s, CardId::Poke);
    assert_eq!(cost(&s, f), 0);
    // A Flatten entering combat after the attack is reduced too.
    let g2 = give(&mut s, CardId::Flatten, 0);
    assert_eq!(cost(&s, g2), 0);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, f), 2);
    // A player attack does not reduce it.
    let mut s = start("NB", &[(CardId::Flatten, 0), (STRIKE, 0)], &[], &[DUMMY]);
    summon(&mut s, 3);
    go(&mut s, STRIKE);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Flatten)), 2);
}

#[test]
fn fetch_draws_only_on_its_first_play_each_turn() {
    let mut s = with_osty(CardId::Fetch, 0, 3);
    top_of_draw(&mut s, STRIKE);
    top_of_draw(&mut s, STRIKE);
    let f = find(&s, PileType::Hand, CardId::Fetch);
    go(&mut s, CardId::Fetch);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
    move_to(&mut s, f, PileType::Hand);
    go(&mut s, CardId::Fetch);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
    // No Osty: no draw either.
    let mut s = solo(CardId::Fetch, 0);
    top_of_draw(&mut s, STRIKE);
    go(&mut s, CardId::Fetch);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 0);
}

#[test]
fn high_five_hits_all_applies_vulnerable_and_needs_osty() {
    for (up, dmg, vuln) in [(0, 11, 2), (1, 13, 3)] {
        let mut s = start("NB", &[(CardId::HighFive, up), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let hf = find(&s, PileType::Hand, CardId::HighFive);
        assert!(!card::can_play(&s.g, hf));
        summon(&mut s, 2);
        assert!(card::can_play(&s.g, hf));
        let hs = [hp(&s, enemy(&s, 0)), hp(&s, enemy(&s, 1))];
        go(&mut s, CardId::HighFive);
        for i in 0..2 {
            assert_eq!(hs[i] - hp(&s, enemy(&s, i)), dmg);
            assert_eq!(power(&s, enemy(&s, i), PowerId::VulnerablePower), vuln);
        }
    }
}

#[test]
fn bone_shards_hits_all_blocks_and_kills_osty() {
    for (up, n) in [(0, 9), (1, 12)] {
        let mut s = start("NB", &[(CardId::BoneShards, up), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        summon(&mut s, 4);
        let hs = [hp(&s, enemy(&s, 0)), hp(&s, enemy(&s, 1))];
        go(&mut s, CardId::BoneShards);
        assert_eq!((hs[0] - hp(&s, enemy(&s, 0)), hs[1] - hp(&s, enemy(&s, 1))), (n, n));
        assert_eq!(block(&s, P), n);
        assert!(!s.g.is_osty_alive_of(PlayerId::P0));
    }
    // Without Osty nothing happens, not even the block.
    let s = played(CardId::BoneShards, 0);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn right_hand_hand_returns_from_discard_when_a_two_cost_card_is_played() {
    let mut s = start("NB", &[(CardId::RightHandHand, 0), (CardId::Flatten, 0), (DEF, 0), (CardId::Poke, 0)], &[], &[DUMMY]);
    summon(&mut s, 3);
    go(&mut s, CardId::RightHandHand);
    assert_eq!(count_in(&s, PileType::Discard, CardId::RightHandHand), 1);
    go(&mut s, DEF);
    assert_eq!(count_in(&s, PileType::Discard, CardId::RightHandHand), 1);
    // Flatten was made free by the Osty attack, but its energy *value* is what it would have cost: 0 now.
    let f = find(&s, PileType::Hand, CardId::Flatten);
    assert_eq!(cost(&s, f), 0);
    go(&mut s, CardId::Flatten);
    assert_eq!(count_in(&s, PileType::Discard, CardId::RightHandHand), 1);
    // A card that really costs 2+ brings it back.
    give(&mut s, CardId::Bury, 0);
    go(&mut s, CardId::Bury);
    assert_eq!(count_in(&s, PileType::Hand, CardId::RightHandHand), 1);
}

#[test]
fn sic_em_marks_the_target_and_osty_hits_on_it_summon() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = start("NB", &[(CardId::SicEm, up), (CardId::Poke, 0), (STRIKE, 0)], &[], &[DUMMY, DUMMY]);
        summon(&mut s, 5);
        let (e, o) = (e0(&s), osty(&s));
        go(&mut s, CardId::SicEm);
        // The power is applied after the attack, so Sic 'Em's own hit does not summon.
        assert_eq!((power(&s, e, PowerId::SicEmPower), max_hp(&s, o)), (n, 5));
        go(&mut s, CardId::Poke);
        assert_eq!(max_hp(&s, o), 5 + n);
        // The player's own attack does not trigger it.
        go(&mut s, STRIKE);
        assert_eq!(max_hp(&s, o), 5 + n);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, e, PowerId::SicEmPower), 0);
    }
    // Applied even without Osty.
    let s = played(CardId::SicEm, 0);
    assert_eq!(power(&s, e0(&s), PowerId::SicEmPower), 3);
}

#[test]
fn rattle_hits_once_more_per_osty_attack_this_turn() {
    let mut s = start("NB", &[(CardId::Rattle, 0), (CardId::Poke, 0), (CardId::Poke, 0)], &[], &[DUMMY]);
    summon(&mut s, 5);
    let e = e0(&s);
    go(&mut s, CardId::Poke);
    go(&mut s, CardId::Poke);
    let h = hp(&s, e);
    go(&mut s, CardId::Rattle);
    assert_eq!(h - hp(&s, e), 7 * 3);
}

#[test]
fn protector_adds_ostys_max_hp() {
    assert_eq!(osty_dealt(CardId::Protector, 0, 7), 17);
    assert_eq!(osty_dealt(CardId::Protector, 1, 7), 22);
    // Max HP, not current HP.
    let mut s = with_osty(CardId::Protector, 0, 7);
    let (e, o) = (e0(&s), osty(&s));
    hurt(&mut s, o, 5);
    let h = hp(&s, e);
    go(&mut s, CardId::Protector);
    assert_eq!(h - hp(&s, e), 17);
    let s = solo(CardId::Protector, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Protector)), 0);
}

#[test]
fn unleash_adds_ostys_current_hp() {
    assert_eq!(osty_dealt(CardId::Unleash, 0, 7), 13);
    assert_eq!(osty_dealt(CardId::Unleash, 1, 7), 16);
    let mut s = with_osty(CardId::Unleash, 0, 7);
    let (e, o) = (e0(&s), osty(&s));
    hurt(&mut s, o, 5);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::Unleash);
    // (6 + 2) * 1.5 = 12
    assert_eq!(h - hp(&s, e), 12);
    assert_eq!(dealt(CardId::Unleash, 0), 0);
}

#[test]
fn squeeze_counts_other_osty_attack_cards_in_all_piles() {
    for (up, base, extra) in [(0, 25, 5), (1, 30, 6)] {
        let mut s = start("NB", &[(CardId::Squeeze, up), (CardId::Poke, 0), (DEF, 0)], &[], &[DUMMY]);
        summon(&mut s, 1);
        give_to(&mut s, CardId::Snap, 0, PileType::Draw);
        give_to(&mut s, CardId::Flatten, 0, PileType::Discard);
        give_to(&mut s, CardId::Squeeze, 0, PileType::Exhaust);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Squeeze);
        assert_eq!(h - hp(&s, e), base + extra * 4);
    }
}

#[test]
fn sacrifice_kills_osty_for_block_twice_its_max_hp() {
    let mut s = with_osty(CardId::Sacrifice, 0, 9);
    let o = osty(&s);
    hurt(&mut s, o, 5);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, CardId::Sacrifice);
    // 18 * 0.75 = 13.5 -> 13
    assert_eq!(block(&s, P), 13);
    assert!(!s.g.is_osty_alive_of(PlayerId::P0));
    let s = played(CardId::Sacrifice, 0);
    assert_eq!(block(&s, P), 0);
    let s = solo(CardId::Sacrifice, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Sacrifice)), 0);
}

// ------------------------------------------------------------------ cards: the rest

#[test]
fn banshees_cry_costs_two_less_per_ethereal_card_played_this_combat() {
    let mut s = start("NB", &[(CardId::BansheesCry, 0), (CardId::Defile, 0), (CardId::Defile, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
    let b = find(&s, PileType::Hand, CardId::BansheesCry);
    assert_eq!(cost(&s, b), 9);
    go(&mut s, DEF);
    assert_eq!(cost(&s, b), 9);
    go(&mut s, CardId::Defile);
    assert_eq!(cost(&s, b), 7);
    go(&mut s, CardId::Defile);
    assert_eq!(cost(&s, b), 5);
    // A copy entering combat now counts the ethereal plays so far; an upgraded one starts from 7.
    let late = give(&mut s, CardId::BansheesCry, 0);
    assert_eq!(cost(&s, late), 5);
    let late_up = give(&mut s, CardId::BansheesCry, 1);
    assert_eq!(cost(&s, late_up), 3);
    // A clone copies the original's modifiers instead of recounting.
    let clone = s.with_cx(|cx| {
        let c = card::create_clone(cx.g, b);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    });
    assert_eq!(cost(&s, clone), 5);
    let hs = [hp(&s, enemy(&s, 0)), hp(&s, enemy(&s, 1))];
    let e_before = en(&s);
    play(&mut s, CardId::BansheesCry, None);
    assert_eq!(e_before - en(&s), 5);
    assert_eq!((hs[0] - hp(&s, enemy(&s, 0)), hs[1] - hp(&s, enemy(&s, 1))), (33, 33));
}

#[test]
fn borrowed_time_gives_energy_and_makes_cards_cost_more_this_turn() {
    for (up, gain) in [(0, 4), (1, 6)] {
        let mut s = solo(CardId::BorrowedTime, up);
        go(&mut s, CardId::BorrowedTime);
        assert_eq!(en(&s), 20 - 1 + gain);
        assert_eq!(power(&s, P, PowerId::BorrowedTimePower), 1);
        let d = find(&s, PileType::Hand, DEF);
        assert_eq!(cost(&s, d), 2);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, PowerId::BorrowedTimePower), 0);
        assert_eq!(cost(&s, find(&s, PileType::Hand, DEF)), 1);
    }
}

#[test]
fn capture_spirit_ignores_block_and_modifiers_and_adds_souls() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::CaptureSpirit, up);
        let e = e0(&s);
        gain_block(&mut s, e, 10);
        apply_power(&mut s, e, PowerId::VulnerablePower, 1);
        apply_power(&mut s, P, PowerId::StrengthPower, 3);
        let h = hp(&s, e);
        let before = counter(&s, Stream::Shuffle);
        go(&mut s, CardId::CaptureSpirit);
        assert_eq!((h - hp(&s, e), block(&s, e)), (n, 10));
        assert_eq!(pile_ids(&s, PileType::Draw), vec![CardId::Soul; n as usize]);
        assert_eq!(counter(&s, Stream::Shuffle), before + n);
    }
}

#[test]
fn death_march_counts_cards_drawn_this_turn_outside_the_hand_draw() {
    for (up, base, extra) in [(0, 8, 4), (1, 9, 6)] {
        let mut s = start("NB", &[(CardId::DeathMarch, up), (CardId::Scourge, 1), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
        top_of_draw(&mut s, DEF);
        top_of_draw(&mut s, DEF);
        let e = e0(&s);
        go(&mut s, CardId::Scourge);
        let h = hp(&s, e);
        go(&mut s, CardId::DeathMarch);
        assert_eq!(h - hp(&s, e), base + extra * 2);
    }
    // The five cards of the turn's hand draw do not count.
    assert_eq!(dealt(CardId::DeathMarch, 0), 8);
}

#[test]
fn debilitate_doubles_the_effect_of_vulnerable_and_weak() {
    for (up, dmg, n) in [(0, 10, 2), (1, 12, 3)] {
        let mut s = solo(CardId::Debilitate, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Debilitate);
        assert_eq!((h - hp(&s, e), power(&s, e, PowerId::DebilitatePower)), (dmg, n));
        assert_eq!(modified_ten(&s, e, P, None), Dec::from_i32(10));
        apply_power(&mut s, e, PowerId::VulnerablePower, 1);
        // 1.5 + (1.5 - 1) = 2
        assert_eq!(modified_ten(&s, e, P, None), Dec::from_i32(20));
        apply_power(&mut s, e, PowerId::WeakPower, 1);
        // 0.75 - (1 - 0.75) = 0.5
        assert_eq!(modified_ten(&s, P, e, None), Dec::from_i32(5));
        // Ticks down at the end of its owner's turn.
        end_turns(&mut s, 1);
        assert_eq!(power(&s, e, PowerId::DebilitatePower), n - 1);
    }
}

#[test]
fn drain_power_upgrades_random_cards_in_the_discard_pile() {
    for (up, dmg, n) in [(0, 10, 2), (1, 12, 3)] {
        let mut s = solo(CardId::DrainPower, up);
        for _ in 0..4 {
            give_to(&mut s, DEF, 0, PileType::Discard);
        }
        give_to(&mut s, DEF, 1, PileType::Discard);
        let e = e0(&s);
        let h = hp(&s, e);
        let before = counter(&s, Stream::CombatCardSelection);
        go(&mut s, CardId::DrainPower);
        assert_eq!(h - hp(&s, e), dmg);
        let upgraded = s.g.combat().pcs[0].discard.iter().filter(|c| s.g.card(**c).id == DEF && s.g.card(**c).upgrade == 1).count();
        assert_eq!(upgraded, 1 + n);
        // UnstableShuffle of the four upgradable cards: three draws.
        assert_eq!(counter(&s, Stream::CombatCardSelection), before + 3);
    }
}

#[test]
fn dredge_moves_chosen_discards_to_the_hand() {
    let mut s = solo(CardId::Dredge, 0);
    for c in [STRIKE, CardId::Bury, CardId::Reap, CardId::Defile] {
        give_to(&mut s, c, 0, PileType::Discard);
    }
    go(&mut s, CardId::Dredge);
    let (req, _) = s.pending_choice().expect("choice");
    assert_eq!((req.min, req.max, req.cards.len()), (3, 3, 4));
    pick_card(&mut s, CardId::Bury);
    pick_card(&mut s, CardId::Reap);
    pick_card(&mut s, CardId::Defile);
    assert_eq!(hand_ids(&s), vec![DEF, DEF, DEF, DEF, CardId::Bury, CardId::Reap, CardId::Defile]);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![STRIKE]);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Dredge]);
    // Limited by the room left in the hand: 8 cards in hand after playing -> only 2.
    let mut s = solo(CardId::Dredge, 0);
    for _ in 0..4 {
        give(&mut s, DEF, 0);
    }
    for c in [STRIKE, CardId::Bury, CardId::Reap] {
        give_to(&mut s, c, 0, PileType::Discard);
    }
    go(&mut s, CardId::Dredge);
    let (req, _) = s.pending_choice().expect("choice");
    assert_eq!((req.min, req.max), (2, 2));
    let s = solo(CardId::Dredge, 1);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Dredge), Keywords::RETAIN));
}

#[test]
fn eidolon_exhausts_the_hand_and_grants_intangible_for_nine_cards() {
    let s = played(CardId::Eidolon, 0);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![DEF; 4]);
    assert_eq!(power(&s, P, PowerId::IntangiblePower), 0);
    let mut s = solo(CardId::Eidolon, 0);
    for _ in 0..5 {
        give(&mut s, DEF, 0);
    }
    go(&mut s, CardId::Eidolon);
    assert_eq!(pile_ids(&s, PileType::Exhaust).len(), 9);
    assert_eq!(power(&s, P, PowerId::IntangiblePower), 1);
    let s = solo(CardId::Eidolon, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Eidolon)), 1);
}

#[test]
fn enfeebling_touch_removes_strength_temporarily() {
    for (up, n) in [(0, 8), (1, 11)] {
        let s = played(CardId::EnfeeblingTouch, up);
        let e = e0(&s);
        assert_eq!((power(&s, e, PowerId::EnfeeblingTouchPower), power(&s, e, PowerId::StrengthPower)), (n, -n));
    }
}

#[test]
fn eradicate_hits_x_times() {
    for (up, dmg) in [(0, 11), (1, 14)] {
        let mut s = solo(CardId::Eradicate, up);
        energy(&mut s, 3);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Eradicate);
        assert_eq!((h - hp(&s, e), en(&s)), (dmg * 3, 0));
    }
    let mut s = solo(CardId::Eradicate, 0);
    energy(&mut s, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Eradicate);
    assert_eq!(hp(&s, e), h);
}

#[test]
fn fear_attacks_and_applies_vulnerable() {
    for (up, dmg, v) in [(0, 7, 1), (1, 8, 2)] {
        let mut s = solo(CardId::Fear, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Fear);
        assert_eq!((h - hp(&s, e), power(&s, e, PowerId::VulnerablePower)), (dmg, v));
    }
}

#[test]
fn friendship_trades_strength_for_energy_each_turn() {
    for (up, loss) in [(0, 2), (1, 1)] {
        let mut s = played(CardId::Friendship, up);
        assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::FriendshipPower)), (-loss, 1));
        end_turns(&mut s, 1);
        assert_eq!(en(&s), 4);
    }
}

#[test]
fn multiplayer_only_cards_are_not_in_the_unlocked_pool() {
    sts2::init();
    let pool = sts2::core::prelude::CardFactory::unlocked_cards(CardPoolId::NecrobinderCardPool);
    assert!(!pool.contains(&CardId::GlimpseBeyond));
    assert!(!pool.contains(&CardId::LegionOfBone));
    assert!(pool.contains(&CardId::Bodyguard));
    // Ported literally all the same.
    let mut s = solo(DEF, 0);
    give(&mut s, CardId::GlimpseBeyond, 0);
    give(&mut s, CardId::LegionOfBone, 1);
    play(&mut s, CardId::GlimpseBeyond, None);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![CardId::Soul; 3]);
    play(&mut s, CardId::LegionOfBone, None);
    assert_eq!(max_hp(&s, osty(&s)), 8);
}

#[test]
fn graveblast_returns_a_discarded_card_to_the_hand() {
    for (up, dmg) in [(0, 4), (1, 6)] {
        let mut s = solo(CardId::Graveblast, up);
        give_to(&mut s, STRIKE, 0, PileType::Discard);
        give_to(&mut s, CardId::Bury, 0, PileType::Discard);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Graveblast);
        pick_card(&mut s, CardId::Bury);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Bury), 1);
        // The upgrade removes Exhaust.
        let pile = if up == 0 { PileType::Exhaust } else { PileType::Discard };
        assert_eq!(count_in(&s, pile, CardId::Graveblast), 1);
    }
}

#[test]
fn hang_multiplies_later_hangs_and_doubles_its_power() {
    let mut s = start("NB", &[(CardId::Hang, 0), (CardId::Hang, 0), (CardId::Hang, 0), (STRIKE, 0)], &[], &[DUMMY]);
    let e = e0(&s);
    let mut seen = Vec::new();
    for _ in 0..3 {
        let h = hp(&s, e);
        go(&mut s, CardId::Hang);
        seen.push((h - hp(&s, e), power(&s, e, PowerId::HangPower)));
    }
    assert_eq!(seen, vec![(10, 2), (20, 4), (40, 8)]);
    // Only Hang is multiplied.
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6);
    assert_eq!(dealt(CardId::Hang, 1), 13);
}

#[test]
fn misery_spreads_the_targets_debuffs_to_the_other_enemies() {
    for (up, dmg) in [(0, 10), (1, 13)] {
        let mut s = start("NB", &[(CardId::Misery, up), (DEF, 0)], &[], &[DUMMY, DUMMY, DUMMY]);
        let (a, b, c) = (enemy(&s, 0), enemy(&s, 1), enemy(&s, 2));
        apply_by_player(&mut s, a, PowerId::VulnerablePower, 2);
        apply_by_player(&mut s, a, PowerId::WeakPower, 1);
        apply_by_player(&mut s, a, DOOM, 5);
        apply_by_player(&mut s, a, PowerId::StrengthPower, 3);
        apply_by_player(&mut s, b, PowerId::VulnerablePower, 1);
        let h = hp(&s, a);
        go(&mut s, CardId::Misery);
        // 7 (9) * 1.5, truncated
        assert_eq!(h - hp(&s, a), dmg);
        assert_eq!((power(&s, b, PowerId::VulnerablePower), power(&s, c, PowerId::VulnerablePower)), (3, 2));
        for x in [b, c] {
            assert_eq!((power(&s, x, PowerId::WeakPower), power(&s, x, DOOM)), (1, 5));
            // Buffs are not copied.
            assert_eq!(power(&s, x, PowerId::StrengthPower), 0);
        }
        assert_eq!((power(&s, a, PowerId::VulnerablePower), power(&s, a, DOOM)), (2, 5));
    }
    let s = solo(CardId::Misery, 1);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Misery), Keywords::RETAIN));
}

#[test]
fn misery_copies_a_temporary_strength_loss_once() {
    let mut s = start("NB", &[(CardId::Misery, 0), (CardId::EnfeeblingTouch, 0)], &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    go(&mut s, CardId::EnfeeblingTouch);
    go(&mut s, CardId::Misery);
    // Strength -8 is copied as a debuff; the copied EnfeeblingTouchPower ignores its own first application.
    assert_eq!((power(&s, b, PowerId::StrengthPower), power(&s, b, PowerId::EnfeeblingTouchPower)), (-8, 8));
    assert_eq!((power(&s, a, PowerId::StrengthPower), power(&s, a, PowerId::EnfeeblingTouchPower)), (-8, 8));
    end_turns(&mut s, 1);
    assert_eq!((power(&s, b, PowerId::StrengthPower), power(&s, b, PowerId::EnfeeblingTouchPower)), (0, 0));
}

#[test]
fn neurosurge_gives_energy_and_cards_and_dooms_you_each_turn() {
    for (up, gain) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::Neurosurge, up);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, STRIKE);
        go(&mut s, CardId::Neurosurge);
        assert_eq!(en(&s), 20 + gain);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), 2);
        assert_eq!((power(&s, P, PowerId::NeurosurgePower), power(&s, P, DOOM)), (3, 0));
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, DOOM), 3);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, DOOM), 6);
    }
}

#[test]
fn parse_draws() {
    for (up, n) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::Parse, up);
        for _ in 0..5 {
            top_of_draw(&mut s, STRIKE);
        }
        go(&mut s, CardId::Parse);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), n);
    }
}

#[test]
fn pull_from_below_hits_once_per_ethereal_card_played_this_combat() {
    for (up, dmg) in [(0, 5), (1, 7)] {
        let mut s = start("NB", &[(CardId::PullFromBelow, up), (CardId::Defile, 0), (CardId::Defy, 0), (DEF, 0)], &[], &[DUMMY]);
        let e = e0(&s);
        go(&mut s, DEF);
        go(&mut s, CardId::Defile);
        go(&mut s, CardId::Defy);
        let h = hp(&s, e);
        go(&mut s, CardId::PullFromBelow);
        assert_eq!(h - hp(&s, e), dmg * 2);
    }
    assert_eq!(dealt(CardId::PullFromBelow, 0), 0);
}

#[test]
fn putrefy_applies_weak_and_vulnerable() {
    for (up, n) in [(0, 2), (1, 3)] {
        let s = played(CardId::Putrefy, up);
        let e = e0(&s);
        assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (n, n));
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Putrefy]);
    }
}

#[test]
fn reave_attacks_and_adds_a_soul_upgraded_with_the_card() {
    for (up, dmg) in [(0u8, 9), (1, 11)] {
        let mut s = solo(CardId::Reave, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Reave);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(pile_ids(&s, PileType::Draw), vec![CardId::Soul]);
        assert_eq!(s.g.card(s.g.combat().pcs[0].draw[0]).upgrade, up);
    }
}

#[test]
fn sculpting_strike_makes_a_chosen_card_ethereal() {
    for (up, dmg) in [(0, 9), (1, 12)] {
        let mut s = start("NB", &[(CardId::SculptingStrike, up), (DEF, 0), (STRIKE, 0), (CardId::Defile, 0)], &[], &[DUMMY]);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::SculptingStrike);
        let (req, _) = s.pending_choice().expect("choice");
        assert_eq!(req.cards.len(), 2);
        pick_card(&mut s, DEF);
        assert_eq!(h - hp(&s, e), dmg);
        assert!(kw(&s, find(&s, PileType::Hand, DEF), Keywords::ETHEREAL));
        assert!(!kw(&s, find(&s, PileType::Hand, STRIKE), Keywords::ETHEREAL));
    }
}

#[test]
fn seance_transforms_a_draw_pile_card_into_a_soul() {
    let mut s = solo(CardId::Seance, 0);
    top_of_draw(&mut s, CardId::Bury);
    top_of_draw(&mut s, STRIKE);
    go(&mut s, CardId::Seance);
    assert!(matches!(s.context(), Context::Choice(SelectKind::CombatPile)));
    pick_card(&mut s, CardId::Bury);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![STRIKE, CardId::Soul]);
    let s = solo(CardId::Seance, 1);
    let c = find(&s, PileType::Hand, CardId::Seance);
    assert_eq!(cost(&s, c), 0);
    assert!(kw(&s, c, Keywords::ETHEREAL));
}

#[test]
fn severance_puts_a_soul_in_draw_discard_and_hand() {
    for (up, dmg) in [(0, 13), (1, 18)] {
        let mut s = solo(CardId::Severance, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Severance);
        assert_eq!(h - hp(&s, e), dmg);
        for pile in [PileType::Draw, PileType::Discard, PileType::Hand] {
            assert_eq!(count_in(&s, pile, CardId::Soul), 1, "{pile:?}");
        }
    }
}

#[test]
fn shared_fate_lowers_strength_on_both_sides() {
    for (up, enemy_loss) in [(0, 2), (1, 3)] {
        let s = played(CardId::SharedFate, up);
        assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, e0(&s), PowerId::StrengthPower)), (-2, -enemy_loss));
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::SharedFate]);
    }
}

#[test]
fn soul_storm_counts_exhausted_souls() {
    for (up, extra) in [(0, 2), (1, 3)] {
        let mut s = solo(CardId::SoulStorm, up);
        for _ in 0..3 {
            give_to(&mut s, CardId::Soul, 0, PileType::Exhaust);
        }
        give_to(&mut s, DEF, 0, PileType::Exhaust);
        give_to(&mut s, CardId::Soul, 0, PileType::Discard);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::SoulStorm);
        assert_eq!(h - hp(&s, e), 9 + extra * 3);
    }
}

#[test]
fn the_scythe_grows_permanently_with_each_play() {
    for (up, inc) in [(0, 4), (1, 5)] {
        let mut s = solo(CardId::TheScythe, up);
        let deck_card = s.g.players[0].deck[0];
        assert_eq!(s.g.card(deck_card).var(Var::Damage), Dec::from_i32(13));
        let e = e0(&s);
        let h = hp(&s, e);
        let c = find(&s, PileType::Hand, CardId::TheScythe);
        go(&mut s, CardId::TheScythe);
        assert_eq!(h - hp(&s, e), 13);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::TheScythe]);
        assert_eq!(s.g.card(c).var(Var::Damage), Dec::from_i32(13 + inc));
        assert_eq!(s.g.card(deck_card).var(Var::Damage), Dec::from_i32(13 + inc));
        // The next combat starts from the grown deck card.
        s.end_combat();
        fight(&mut s, &[DUMMY]);
        energy(&mut s, 20);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::TheScythe);
        assert_eq!(h - hp(&s, e), 13 + inc);
        assert_eq!(s.g.card(deck_card).var(Var::Damage), Dec::from_i32(13 + 2 * inc));
        // AfterDowngraded keeps the accumulated damage.
        CardCmd::downgrade(&mut s.g, deck_card);
        assert_eq!(s.g.card(deck_card).var(Var::Damage), Dec::from_i32(13 + 2 * inc));
    }
}

#[test]
fn transfigure_adds_a_replay_and_one_cost() {
    let mut s = start("NB", &[(CardId::Transfigure, 0), (STRIKE, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Transfigure);
    pick_card(&mut s, STRIKE);
    let st = find(&s, PileType::Hand, STRIKE);
    assert_eq!((cost(&s, st), s.g.card(st).base_replay_count), (2, 1));
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 12);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Transfigure]);
    // An X-cost card only gets the replay.
    let mut s = start("NB", &[(CardId::Transfigure, 1), (CardId::Eradicate, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Transfigure);
    let er = find(&s, PileType::Hand, CardId::Eradicate);
    assert_eq!(s.g.card(er).base_replay_count, 1);
    assert!(s.g.card(er).cost.mods.is_empty());
    assert_eq!(pile_ids(&s, PileType::Discard), vec![CardId::Transfigure]);
}

#[test]
fn veilpiercer_attacks_and_makes_the_next_ethereal_card_free() {
    for (up, dmg) in [(0, 10), (1, 13)] {
        let mut s = start("NB", &[(CardId::Veilpiercer, up), (CardId::Defile, 0), (CardId::Defile, 0), (DEF, 0)], &[], &[DUMMY]);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Veilpiercer);
        assert_eq!((h - hp(&s, e), power(&s, P, PowerId::VeilpiercerPower)), (dmg, 1));
        let defiles: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id == CardId::Defile).collect();
        assert_eq!((cost(&s, defiles[0]), cost(&s, defiles[1]), cost(&s, find(&s, PileType::Hand, DEF))), (0, 0, 1));
        // Not free outside the hand.
        let in_draw = give_to(&mut s, CardId::Defile, 0, PileType::Draw);
        assert_eq!(cost(&s, in_draw), 1);
        let before = en(&s);
        go(&mut s, CardId::Defile);
        assert_eq!(en(&s), before);
        assert_eq!(power(&s, P, PowerId::VeilpiercerPower), 0);
        assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Defile)), 1);
    }
}

#[test]
fn wisp_gives_energy_and_exhausts() {
    let s = played(CardId::Wisp, 0);
    assert_eq!(en(&s), 21);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Wisp]);
    let s = solo(CardId::Wisp, 1);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::Wisp), Keywords::RETAIN));
}

#[test]
fn power_cards_apply_their_power() {
    for (c, p, base, upg) in [
        (CardId::Calcify, PowerId::CalcifyPower, 4, 6),
        (CardId::CallOfTheVoid, PowerId::CallOfTheVoidPower, 1, 1),
        (CardId::Countdown, PowerId::CountdownPower, 6, 9),
        (CardId::DanseMacabre, PowerId::DanseMacabrePower, 4, 6),
        (CardId::Demesne, PowerId::DemesnePower, 1, 1),
        (CardId::DevourLife, PowerId::DevourLifePower, 1, 2),
        (CardId::ForbiddenGrimoire, PowerId::ForbiddenGrimoirePower, 1, 1),
        (CardId::Haunt, PowerId::HauntPower, 6, 8),
        (CardId::Lethality, PowerId::LethalityPower, 50, 75),
        (CardId::Pagestorm, PowerId::PagestormPower, 1, 1),
        (CardId::ReaperForm, PowerId::ReaperFormPower, 1, 1),
        (CardId::SentryMode, PowerId::SentryModePower, 1, 1),
        (CardId::Shroud, PowerId::ShroudPower, 2, 3),
        (CardId::SleightOfFlesh, PowerId::SleightOfFleshPower, 9, 13),
        (CardId::SpiritOfAsh, PowerId::SpiritOfAshPower, 4, 5),
    ] {
        assert_eq!(power(&played(c, 0), P, p), base, "{c:?}");
        assert_eq!(power(&played(c, 1), P, p), upg, "{c:?}+");
        // Power cards leave combat when played.
        let s = played(c, 0);
        assert!(!s.g.combat().pcs[0].discard.iter().any(|u| s.g.card(*u).id == c));
    }
}

#[test]
fn power_card_upgrades_that_change_cost_or_keywords() {
    for (c, base, upg) in [(CardId::Demesne, 3, 2), (CardId::ForbiddenGrimoire, 2, 1), (CardId::Pagestorm, 1, 0), (CardId::SentryMode, 2, 1)] {
        let s = solo(c, 0);
        assert_eq!(cost(&s, find(&s, PileType::Hand, c)), base, "{c:?}");
        let s = solo(c, 1);
        assert_eq!(cost(&s, find(&s, PileType::Hand, c)), upg, "{c:?}+");
    }
    let s = solo(CardId::CallOfTheVoid, 1);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::CallOfTheVoid), Keywords::INNATE));
    let s = solo(CardId::ReaperForm, 1);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::ReaperForm), Keywords::RETAIN));
    let s = solo(CardId::ForbiddenGrimoire, 0);
    assert!(kw(&s, find(&s, PileType::Hand, CardId::ForbiddenGrimoire), Keywords::ETERNAL));
}

// ------------------------------------------------------------------ powers

#[test]
fn calcify_power_adds_damage_to_osty_attacks_only() {
    let mut s = start("NB", &[(CardId::Poke, 0), (STRIKE, 0)], &[], &[DUMMY]);
    summon(&mut s, 3);
    apply_power(&mut s, P, PowerId::CalcifyPower, 4);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Poke);
    assert_eq!(h - hp(&s, e), 10);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 6);
    // Unpowered damage from Osty is not raised.
    let o = osty(&s);
    let h = hp(&s, e);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(5), ValueProp::UNPOWERED | ValueProp::MOVE, Some(o), None).map(|_| ()));
    assert_eq!(h - hp(&s, e), 5);
}

#[test]
fn call_of_the_void_power_adds_random_ethereal_cards_before_each_hand_draw() {
    let mut s = start("NB", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::CallOfTheVoidPower, 2);
    let before = counter(&s, Stream::CombatCardGeneration);
    end_turns(&mut s, 1);
    let generated: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(generated.len(), 2);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
    // They are added before the draw, so they sit first in the hand.
    assert_eq!(&s.g.combat().pcs[0].hand[..2], &generated[..]);
    for c in generated {
        assert!(s.g.card(c).keywords.contains(Keywords::ETHEREAL));
        let def = s.g.card(c).def();
        assert!(!matches!(def.rarity, CardRarity::Basic | CardRarity::Ancient));
        assert_eq!(def.pool, Some(CardPoolId::NecrobinderCardPool));
    }
    // Two whole-pool shuffles.
    assert!(counter(&s, Stream::CombatCardGeneration) > before + 100);
}

#[test]
fn countdown_power_dooms_a_random_enemy_each_turn() {
    let mut s = start("NB", &of(DEF, 5), &[], &[DUMMY, DUMMY]);
    apply_power(&mut s, P, PowerId::CountdownPower, 6);
    let before = counter(&s, Stream::CombatTargets);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, enemy(&s, 0), DOOM) + power(&s, enemy(&s, 1), DOOM), 6);
    assert_eq!(counter(&s, Stream::CombatTargets), before + 1);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, enemy(&s, 0), DOOM) + power(&s, enemy(&s, 1), DOOM), 12);
}

#[test]
fn danse_macabre_power_blocks_when_a_two_cost_card_is_played() {
    let mut s = start("NB", &[(DEF, 0), (CardId::Bury, 0), (CardId::Flatten, 0)], &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::DanseMacabrePower, 4);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, DEF);
    // 5 * 0.75 = 3 (cost 1: no bonus)
    assert_eq!(block(&s, P), 3);
    go(&mut s, CardId::Bury);
    // Unpowered: not reduced by Frail.
    assert_eq!(block(&s, P), 7);
    go(&mut s, CardId::Flatten);
    assert_eq!(block(&s, P), 11);
}

#[test]
fn demesne_power_adds_energy_and_draw_each_turn() {
    let mut s = start("NB", &of(DEF, 8), &[], &[DUMMY]);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    apply_power(&mut s, P, PowerId::DemesnePower, 1);
    end_turns(&mut s, 1);
    assert_eq!((en(&s), s.g.combat().pcs[0].hand.len()), (4, 6));
}

#[test]
fn devour_life_power_summons_when_a_soul_is_played() {
    let mut s = solo(DEF, 0);
    apply_power(&mut s, P, PowerId::DevourLifePower, 2);
    give(&mut s, CardId::Soul, 0);
    go(&mut s, DEF);
    assert!(s.g.osty_of(PlayerId::P0).is_none());
    play(&mut s, CardId::Soul, None);
    assert_eq!(max_hp(&s, osty(&s)), 2);
}

#[test]
fn doom_kills_at_the_end_of_the_owners_turn_when_hp_is_at_or_below_it() {
    let mut s = start("NB", &of(DEF, 5), &[], &[DUMMY, MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    let (a, b) = (enemy(&s, 1), enemy(&s, 2));
    apply_power(&mut s, a, DOOM, 10);
    apply_power(&mut s, b, DOOM, 9);
    assert!(s.g.is_alive(a));
    end_turns(&mut s, 1);
    assert!(s.g.is_dead(a));
    assert!(s.g.is_alive(b));
    // Doom is not consumed.
    assert_eq!(power(&s, b, DOOM), 9);
    hurt(&mut s, b, 1);
    end_turns(&mut s, 1);
    assert!(s.g.is_dead(b));
}

#[test]
fn doom_on_the_player_kills_at_the_end_of_the_players_turn() {
    let mut s = start("NB", &of(DEF, 5), &[], &[DUMMY]);
    let h = player_hp(&s);
    apply_power(&mut s, P, DOOM, h - 1);
    end_turns(&mut s, 1);
    assert!(!s.g.lost);
    hurt(&mut s, P, 1);
    end_turns(&mut s, 1);
    assert!(s.g.lost);
}

#[test]
fn hang_power_only_multiplies_hang() {
    let mut s = solo(CardId::Hang, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::HangPower, 3);
    let hang = find(&s, PileType::Hand, CardId::Hang);
    let def = find(&s, PileType::Hand, DEF);
    assert_eq!(modified_ten(&s, e, P, Some(hang)), Dec::from_i32(30));
    assert_eq!(modified_ten(&s, e, P, Some(def)), Dec::from_i32(10));
    assert_eq!(modified_ten(&s, e, P, None), Dec::from_i32(10));
    assert_eq!(modified_ten(&s, P, e, Some(hang)), Dec::from_i32(10));
}

#[test]
fn haunt_power_makes_a_random_enemy_lose_hp_when_a_soul_is_played() {
    let mut s = solo(DEF, 0);
    apply_power(&mut s, P, PowerId::HauntPower, 6);
    let e = e0(&s);
    gain_block(&mut s, e, 5);
    give(&mut s, CardId::Soul, 0);
    let h = hp(&s, e);
    let before = counter(&s, Stream::CombatTargets);
    go(&mut s, DEF);
    assert_eq!(hp(&s, e), h);
    play(&mut s, CardId::Soul, None);
    assert_eq!((h - hp(&s, e), block(&s, e)), (6, 5));
    assert_eq!(counter(&s, Stream::CombatTargets), before + 1);
}

#[test]
fn lethality_power_boosts_the_first_attack_of_each_turn() {
    let mut s = start("NB", &[(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0)], &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::LethalityPower, 50);
    let e = e0(&s);
    let mut seen = Vec::new();
    go(&mut s, DEF);
    for _ in 0..2 {
        let h = hp(&s, e);
        go(&mut s, STRIKE);
        seen.push(h - hp(&s, e));
    }
    end_turns(&mut s, 1);
    energy(&mut s, 20);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    seen.push(h - hp(&s, e));
    assert_eq!(seen, vec![9, 6, 9]);
    // Preview in hand: the next attack is no longer the first.
    let st = find(&s, PileType::Hand, STRIKE);
    assert_eq!(modified_ten(&s, e, P, Some(st)), Dec::from_i32(10));
}

#[test]
fn lethality_power_covers_every_hit_of_the_first_attack_and_osty_attacks() {
    let mut s = start("NB", &[(CardId::Eradicate, 0), (STRIKE, 0)], &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::LethalityPower, 75);
    energy(&mut s, 2);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Eradicate);
    // 11 * 1.75 = 19.25 -> 19, twice
    assert_eq!(h - hp(&s, e), 38);
    let mut s = start("NB", &[(CardId::Poke, 0), (STRIKE, 0)], &[], &[DUMMY]);
    summon(&mut s, 1);
    apply_power(&mut s, P, PowerId::LethalityPower, 50);
    let h = hp(&s, e);
    go(&mut s, CardId::Poke);
    assert_eq!(h - hp(&s, e), 9);
}

#[test]
fn necro_mastery_power_passes_ostys_hp_loss_to_all_enemies() {
    let mut s = start("NB", &of(DEF, 5), &[], &[DUMMY, DUMMY]);
    summon(&mut s, 10);
    apply_power(&mut s, P, PowerId::NecroMasteryPower, 2);
    let o = osty(&s);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    gain_block(&mut s, a, 50);
    let hs = (hp(&s, a), hp(&s, b));
    hurt(&mut s, o, 3);
    assert_eq!((hs.0 - hp(&s, a), hs.1 - hp(&s, b)), (6, 6));
    // Healing or summoning (a positive change) does nothing; the player's HP loss does nothing.
    summon(&mut s, 4);
    hurt(&mut s, P, 5);
    assert_eq!((hs.0 - hp(&s, a), hs.1 - hp(&s, b)), (6, 6));
}

#[test]
fn pagestorm_power_draws_when_an_ethereal_card_is_drawn() {
    let mut s = solo(DEF, 0);
    apply_power(&mut s, P, PowerId::PagestormPower, 1);
    top_of_draw(&mut s, STRIKE);
    top_of_draw(&mut s, STRIKE);
    top_of_draw(&mut s, CardId::Defile);
    s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
    assert_eq!((count_in(&s, PileType::Hand, CardId::Defile), count_in(&s, PileType::Hand, STRIKE)), (1, 1));
    s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 2);
}

#[test]
fn reaper_form_power_turns_attack_damage_into_doom() {
    let mut s = start("NB", &[(STRIKE, 0), (STRIKE, 0), (CardId::Poke, 0), (DEF, 0)], &[], &[DUMMY]);
    summon(&mut s, 1);
    apply_power(&mut s, P, PowerId::ReaperFormPower, 2);
    let e = e0(&s);
    go(&mut s, STRIKE);
    assert_eq!(power(&s, e, DOOM), 12);
    // Blocked damage counts; Osty's attacks count.
    gain_block(&mut s, e, 4);
    go(&mut s, STRIKE);
    assert_eq!(power(&s, e, DOOM), 24);
    go(&mut s, CardId::Poke);
    assert_eq!(power(&s, e, DOOM), 36);
    // Unpowered damage does not.
    hurt(&mut s, e, 5);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(5), ValueProp::UNPOWERED | ValueProp::MOVE, Some(P), None).map(|_| ()));
    assert_eq!(power(&s, e, DOOM), 36);
}

#[test]
fn reattach_power_keeps_a_dead_segment_in_combat_until_all_are_dead() {
    let mut s = start("NB", &of(DEF, 5), &[], &[MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, a, PowerId::ReattachPower, 25);
    apply_power(&mut s, b, PowerId::ReattachPower, 25);
    hurt(&mut s, a, 10);
    assert!(s.g.is_dead(a));
    assert!(s.in_combat());
    // Still in combat, keeps the power, marked as reviving and cannot be hit even once healed.
    assert!(s.g.combat().enemies.contains(&a));
    assert_eq!(power(&s, a, PowerId::ReattachPower), 25);
    let pa = s.g.get_power(a, PowerId::ReattachPower).unwrap();
    assert_eq!(s.g.power(pa).data[0], 1);
    s.with_cx(|cx| CreatureCmd::heal(cx, a, Dec::from_i32(25)));
    assert!(s.g.is_alive(a));
    assert!(!s.g.is_hittable(a));
    assert_eq!(s.g.hittable_enemies(), vec![b]);
    // The other segment is unaffected.
    let pb = s.g.get_power(b, PowerId::ReattachPower).unwrap();
    assert_eq!(s.g.power(pb).data[0], 0);
    assert!(s.g.is_hittable(b));
}

#[test]
fn reattach_power_lets_the_last_segment_die_for_good() {
    let mut s = start("NB", &of(DEF, 5), &[], &[MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, a, PowerId::ReattachPower, 25);
    apply_power(&mut s, b, PowerId::ReattachPower, 25);
    hurt(&mut s, a, 10);
    hurt(&mut s, b, 10);
    let pb = s.g.get_power(b, PowerId::ReattachPower).unwrap();
    assert_eq!(s.g.power(pb).data[0], 0);
    // Its death is fatal: with every segment dead the combat is ending.
    assert!(hook::is_ending(&s.g));
    s.step(Action::EndTurn);
    assert!(!s.in_combat());
}

#[test]
fn reattach_power_with_one_segment_down_does_not_end_the_combat() {
    let mut s = start("NB", &of(DEF, 5), &[], &[MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, a, PowerId::ReattachPower, 25);
    apply_power(&mut s, b, PowerId::ReattachPower, 25);
    hurt(&mut s, a, 10);
    assert!(!hook::is_ending(&s.g));
    end_turns(&mut s, 1);
    assert!(s.in_combat());
}

#[test]
fn forbidden_grimoire_power_adds_card_removal_rewards_after_combat() {
    use sts2::core::exec::ChoiceItem;
    sts2::init();
    let mut s = Sim::new_run("GRIMOIRE", CharacterId::Necrobinder, 0);
    // Random (fixed-seed) legal actions until the map is reached, then a room combat with a ported encounter.
    let mut rng = sts2::core::dotnet::Rng::new(7);
    let mut guard = 0;
    while !matches!(s.context(), Context::Map) {
        let acts = s.legal_actions().to_vec();
        assert!(!acts.is_empty(), "no legal actions in {:?} after {guard} steps", s.context());
        let a = acts[rng.next_int(acts.len() as i32) as usize];
        s.step(a);
        guard += 1;
        assert!(guard < 200, "map not reached: {:?}", s.context());
    }
    s.with_cx(|cx| sts2::core::run::start_room_combat(cx, EncounterId::NibbitsWeak));
    assert!(matches!(s.context(), Context::CombatPlay), "{:?}", s.context());
    apply_power(&mut s, P, PowerId::ForbiddenGrimoirePower, 2);
    for e in s.g.enemies() {
        s.with_cx(|cx| CreatureCmd::kill(cx, e, true));
    }
    s.step(Action::EndTurn);
    assert!(matches!(s.context(), Context::Choice(SelectKind::Rewards)), "{:?}", s.context());
    let (req, _) = s.pending_choice().expect("rewards");
    let removals = req.items.iter().filter(|i| matches!(i, ChoiceItem::RemoveCard)).count();
    assert_eq!(removals, 2);
}

#[test]
fn forbidden_grimoire_power_does_nothing_in_a_sandbox_combat() {
    let mut s = start("NB", &of(DEF, 5), &[], &[MonsterId::TenHpMonster]);
    apply_power(&mut s, P, PowerId::ForbiddenGrimoirePower, 1);
    let e = e0(&s);
    hurt(&mut s, e, 10);
    s.step(Action::EndTurn);
    assert!(!s.in_combat());
}

#[test]
fn sentry_mode_power_adds_sweeping_gaze_each_turn() {
    let mut s = start("NB", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::SentryModePower, 2);
    end_turns(&mut s, 1);
    assert_eq!(count_in(&s, PileType::Hand, CardId::SweepingGaze), 2);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
}

#[test]
fn shroud_power_blocks_when_you_apply_doom() {
    let mut s = solo(DEF, 0);
    apply_power(&mut s, P, PowerId::ShroudPower, 3);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    apply_by_player(&mut s, e, DOOM, 5);
    assert_eq!(block(&s, P), 3);
    apply_by_player(&mut s, e, DOOM, 5);
    assert_eq!(block(&s, P), 6);
    // Doom from another source, or another power, gives nothing.
    apply_power(&mut s, e, DOOM, 5);
    apply_by_player(&mut s, e, PowerId::WeakPower, 1);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn sleight_of_flesh_power_damages_enemies_you_debuff() {
    let mut s = solo(CardId::EnfeeblingTouch, 0);
    apply_power(&mut s, P, PowerId::SleightOfFleshPower, 9);
    let e = e0(&s);
    let h = hp(&s, e);
    apply_by_player(&mut s, e, PowerId::VulnerablePower, 1);
    assert_eq!(h - hp(&s, e), 9);
    // Unpowered (Vulnerable does not raise it) but blockable.
    gain_block(&mut s, e, 4);
    apply_by_player(&mut s, e, PowerId::WeakPower, 1);
    assert_eq!(h - hp(&s, e), 14);
    // Buffs, debuffs from others and debuffs on yourself do nothing.
    apply_by_player(&mut s, e, PowerId::StrengthPower, 2);
    apply_power(&mut s, e, PowerId::WeakPower, 1);
    apply_by_player(&mut s, P, PowerId::WeakPower, 1);
    assert_eq!(h - hp(&s, e), 14);
    // Negative Strength is a debuff.
    apply_by_player(&mut s, e, PowerId::StrengthPower, -1);
    assert_eq!(h - hp(&s, e), 23);
    // A temporary power is skipped itself; the Strength loss it applies counts once.
    go(&mut s, CardId::EnfeeblingTouch);
    assert_eq!(h - hp(&s, e), 32);
}

#[test]
fn spirit_of_ash_power_blocks_when_an_ethereal_card_is_played() {
    let mut s = start("NB", &[(CardId::Defile, 0), (DEF, 0), (CardId::Parse, 0)], &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::SpiritOfAshPower, 4);
    go(&mut s, CardId::Defile);
    assert_eq!(block(&s, P), 4);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 9);
    go(&mut s, CardId::Parse);
    assert_eq!(block(&s, P), 13);
}

#[test]
fn summon_next_turn_power_summons_once_at_the_start_of_the_next_turn() {
    let mut s = solo(DEF, 0);
    apply_power(&mut s, P, PowerId::SummonNextTurnPower, 4);
    assert!(s.g.osty_of(PlayerId::P0).is_none());
    end_turns(&mut s, 1);
    assert_eq!(max_hp(&s, osty(&s)), 4);
    assert_eq!(power(&s, P, PowerId::SummonNextTurnPower), 0);
    end_turns(&mut s, 1);
    assert_eq!(max_hp(&s, osty(&s)), 4);
}

// ------------------------------------------------------------------ relics

#[test]
fn big_hat_adds_two_ethereal_cards_on_the_first_turn() {
    let mut s = start("NB", &of(DEF, 5), &[RelicId::BigHat], &[DUMMY]);
    let generated: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(generated.len(), 2);
    assert_ne!(s.g.card(generated[0]).id, s.g.card(generated[1]).id);
    for c in &generated {
        let def = s.g.card(*c).def();
        assert!(def.keywords.contains(Keywords::ETHEREAL));
        assert_eq!(def.pool, Some(CardPoolId::NecrobinderCardPool));
    }
    assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
}

#[test]
fn bone_flute_blocks_when_osty_attacks() {
    let mut s = start("NB", &[(CardId::Poke, 0), (STRIKE, 0), (CardId::Rattle, 0)], &[RelicId::BoneFlute], &[DUMMY]);
    summon(&mut s, 2);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 0);
    go(&mut s, CardId::Poke);
    assert_eq!(block(&s, P), 2);
    // Once per attack command, not per hit (Rattle hits twice here).
    go(&mut s, CardId::Rattle);
    assert_eq!(block(&s, P), 4);
}

#[test]
fn book_repair_knife_heals_three_per_enemy_killed_by_doom() {
    let mut s = start("NB", &of(DEF, 5), &[RelicId::BookRepairKnife], &[DUMMY, MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    hurt(&mut s, P, 20);
    let h = player_hp(&s);
    let (a, b) = (enemy(&s, 1), enemy(&s, 2));
    apply_power(&mut s, a, DOOM, 10);
    apply_power(&mut s, b, DOOM, 10);
    end_turns(&mut s, 1);
    assert!(s.g.is_dead(a) && s.g.is_dead(b));
    assert_eq!(player_hp(&s) - h, 6);
}

#[test]
fn book_repair_knife_heals_for_end_of_days_kills() {
    let deck = [(CardId::EndOfDays, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut s = start("NB", &deck, &[RelicId::BookRepairKnife], &[DUMMY, MonsterId::TenHpMonster]);
    hurt(&mut s, P, 20);
    let h = player_hp(&s);
    go(&mut s, CardId::EndOfDays);
    assert_eq!(player_hp(&s) - h, 3);
}

#[test]
fn book_repair_knife_heals_even_when_doom_kills_the_last_enemy() {
    // `Hook.AfterDiedToDoom` is dispatched while the combat is ending.
    let deck = [(CardId::EndOfDays, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut s = start("NB", &deck, &[RelicId::BookRepairKnife], &[MonsterId::TenHpMonster, MonsterId::TenHpMonster]);
    hurt(&mut s, P, 20);
    let h = player_hp(&s);
    go(&mut s, CardId::EndOfDays);
    assert!(!s.in_combat());
    assert_eq!(player_hp(&s) - h, 6);
    // And at the end of the enemy turn.
    let mut s = start("NB", &of(DEF, 5), &[RelicId::BookRepairKnife], &[MonsterId::TenHpMonster]);
    hurt(&mut s, P, 20);
    let h = player_hp(&s);
    let e = e0(&s);
    apply_power(&mut s, e, DOOM, 10);
    end_turns(&mut s, 1);
    assert!(!s.in_combat());
    assert_eq!(player_hp(&s) - h, 3);
}

#[test]
fn bookmark_lowers_the_cost_of_a_retained_card_until_played() {
    let mut s = start("NB", &[(CardId::Reap, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::Bookmark], &[DUMMY]);
    let r = find(&s, PileType::Hand, CardId::Reap);
    let before = counter(&s, Stream::CombatCardSelection);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, r), 2);
    assert_eq!(counter(&s, Stream::CombatCardSelection), before + 1);
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, r), 1);
    energy(&mut s, 20);
    go(&mut s, CardId::Reap);
    assert_eq!((en(&s), cost(&s, r)), (19, 3));
}

#[test]
fn bookmark_ignores_free_and_x_cost_cards() {
    let mut s = start("NB", &[(CardId::Eradicate, 0), (DEF, 0)], &[RelicId::Bookmark], &[DUMMY]);
    let before = counter(&s, Stream::CombatCardSelection);
    end_turns(&mut s, 1);
    assert_eq!(counter(&s, Stream::CombatCardSelection), before);
}

#[test]
fn bound_phylactery_summons_osty_at_combat_start_and_each_later_turn() {
    let mut s = start("NB", &of(DEF, 5), &[RelicId::BoundPhylactery], &[DUMMY]);
    let o = osty(&s);
    assert_eq!((hp(&s, o), max_hp(&s, o)), (1, 1));
    end_turns(&mut s, 1);
    assert_eq!((hp(&s, o), max_hp(&s, o)), (2, 2));
    end_turns(&mut s, 1);
    assert_eq!((hp(&s, o), max_hp(&s, o)), (3, 3));
    // The Necrobinder starts with it.
    sts2::init();
    let mut s = Sim::sandbox(&SandboxSpec::new("NB", CharacterId::Necrobinder));
    fight(&mut s, &[DUMMY]);
    assert_eq!(max_hp(&s, osty(&s)), 1);
}

#[test]
fn funerary_mask_shuffles_three_souls_into_the_draw_pile_on_turn_one() {
    let mut s = start("NB", &of(DEF, 7), &[RelicId::FuneraryMask], &[DUMMY]);
    let souls = count_in(&s, PileType::Hand, CardId::Soul) + count_in(&s, PileType::Draw, CardId::Soul);
    assert_eq!(souls, 3);
    assert_eq!(s.g.combat().pcs[0].hand.len() + s.g.combat().pcs[0].draw.len(), 10);
    end_turns(&mut s, 1);
    let all: usize = ALL_PILES.iter().map(|p| count_in(&s, *p, CardId::Soul)).sum();
    assert_eq!(all, 3);
}

#[test]
fn ivory_tile_refunds_one_energy_for_three_cost_cards() {
    let mut s = start("NB", &[(CardId::Reap, 0), (DEF, 0), (CardId::Flatten, 0)], &[RelicId::IvoryTile], &[DUMMY]);
    go(&mut s, CardId::Reap);
    assert_eq!(en(&s), 18);
    go(&mut s, CardId::Flatten);
    assert_eq!(en(&s), 16);
    go(&mut s, DEF);
    assert_eq!(en(&s), 15);
}

#[test]
fn undying_sigil_halves_attacks_from_doomed_enemies() {
    let mut s = start("NB", &of(DEF, 5), &[RelicId::UndyingSigil], &[MonsterId::TenHpMonster, DUMMY]);
    let e = e0(&s);
    assert_eq!(modified_ten(&s, P, e, None), Dec::from_i32(10));
    apply_power(&mut s, e, DOOM, 9);
    assert_eq!(modified_ten(&s, P, e, None), Dec::from_i32(10));
    apply_power(&mut s, e, DOOM, 1);
    assert_eq!(modified_ten(&s, P, e, None), Dec::from_i32(5));
    // Only powered attacks against the player.
    assert_eq!(modified_ten(&s, enemy(&s, 1), e, None), Dec::from_i32(10));
    let unpowered = hook::modify_damage(&s.g, Some(P), Some(e), Dec::from_i32(10), ValueProp::UNPOWERED, None, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0;
    assert_eq!(unpowered, Dec::from_i32(10));
}

// ------------------------------------------------------------------ potions

fn with_potion(potion: PotionId, monsters: &[MonsterId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("NB", CharacterId::Necrobinder);
    spec.deck = Some(of(DEF, 5));
    spec.relics = Some(vec![]);
    spec.potions = vec![potion];
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, monsters);
    s
}

#[test]
fn bone_brew_summons_fifteen() {
    let mut s = with_potion(PotionId::BoneBrew, &[DUMMY]);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    let o = osty(&s);
    assert_eq!((hp(&s, o), max_hp(&s, o)), (15, 15));
    assert!(s.g.players[0].potions[0].is_none());
}

#[test]
fn pot_of_ghouls_adds_two_souls_to_the_hand() {
    let mut s = with_potion(PotionId::PotOfGhouls, &[DUMMY]);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(count_in(&s, PileType::Hand, CardId::Soul), 2);
}

#[test]
fn potion_of_doom_applies_thirty_three_doom() {
    let mut s = with_potion(PotionId::PotionOfDoom, &[DUMMY, DUMMY]);
    let t = enemy(&s, 1);
    s.step(Action::UsePotion { slot: 0, target: Some(t) });
    assert_eq!((power(&s, t, DOOM), power(&s, e0(&s), DOOM)), (33, 0));
    // Applied by the player: counts for Death's Door.
    let applied = s.g.history().iter().any(|e| matches!(e.kind, HistoryKind::PowerReceived { power: PowerId::DoomPower, applier: Some(P), .. }));
    assert!(applied);
}

// ------------------------------------------------------------------ Osty

#[test]
fn osty_does_nothing_for_six_turns_at_any_ascension() {
    for asc in [0u8, 10] {
        let mut s = game_asc("NB", CharacterId::Necrobinder, &of(DEF, 5), &[], asc);
        fight(&mut s, &[DUMMY]);
        summon(&mut s, 7);
        let o = osty(&s);
        let graph = sts2::core::monster::graph_of(&s.g, o);
        assert_eq!(graph.index_of("NOTHING_MOVE"), Some(0));
        let (ph, eh) = (player_hp(&s), hp(&s, e0(&s)));
        for _ in 0..6 {
            end_turns(&mut s, 1);
            assert_eq!((player_hp(&s), hp(&s, e0(&s)), hp(&s, o), max_hp(&s, o)), (ph, eh, 7, 7));
            assert_eq!(s.g.creature(o).side, CombatSide::Player);
        }
        // No move of Osty's was ever performed or recorded as an attack.
        let acted = s.g.history().iter().any(|e| e.actor == Some(o) && matches!(e.kind, HistoryKind::CreatureAttacked { .. }));
        assert!(!acted);
    }
}

#[test]
fn osty_starts_at_one_hp_before_the_summon_sets_it() {
    sts2::init();
    assert_eq!((MonsterId::Osty.def().min_hp.get(0), MonsterId::Osty.def().max_hp.get(10)), (1, 1));
}

// ------------------------------------------------------------------ smoke

/// Random legal actions with every Necrobinder card, relic and potion in play: nothing may panic or hang,
/// and the same seed must give the same state.
#[test]
fn random_playouts_with_the_whole_package_are_stable_and_deterministic() {
    sts2::init();
    let pool: Vec<CardId> = CardId::ALL.iter().copied().filter(|c| c.def().pool == Some(CardPoolId::NecrobinderCardPool)).collect();
    assert_eq!(pool.len(), 88);
    let relics = vec![
        RelicId::BoundPhylactery,
        RelicId::BigHat,
        RelicId::BoneFlute,
        RelicId::BookRepairKnife,
        RelicId::Bookmark,
        RelicId::FuneraryMask,
        RelicId::IvoryTile,
        RelicId::UndyingSigil,
    ];
    let run = |seed: u32| -> u64 {
        let mut spec = SandboxSpec::new(&format!("SMOKE{seed}"), CharacterId::Necrobinder);
        // A different 30-card slice of the pool per seed, some upgraded.
        let deck: Vec<(CardId, u8)> = (0..30).map(|i| (pool[(seed as usize * 13 + i * 3) % pool.len()], (i % 3 == 0) as u8)).collect();
        spec.deck = Some(deck);
        spec.relics = Some(relics.clone());
        spec.potions = vec![PotionId::BoneBrew, PotionId::PotOfGhouls, PotionId::PotionOfDoom];
        spec.max_hp = Some(500);
        spec.hp = Some(500);
        let mut s = Sim::sandbox(&spec);
        fight(&mut s, &[MonsterId::SingleAttackMoveMonster, DUMMY, MonsterId::TenHpMonster, MonsterId::SingleAttackMoveMonster]);
        let mut rng = sts2::core::dotnet::Rng::new(seed);
        let mut steps = 0;
        while (s.in_combat() || s.pending_choice().is_some()) && steps < 600 {
            let acts = s.legal_actions().to_vec();
            assert!(!acts.is_empty(), "no legal actions in {:?} (seed {seed}, step {steps})", s.context());
            s.step(acts[rng.next_int(acts.len() as i32) as usize]);
            steps += 1;
        }
        assert!(steps > 20, "seed {seed} ended after {steps} steps");
        s.state_hash()
    };
    for seed in 0..40 {
        assert_eq!(run(seed), run(seed), "seed {seed}");
    }
}
