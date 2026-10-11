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
        cx.combat_mut().energy = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().energy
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
    sim.g.combat().pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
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
        let c = combat::create_card(cx.g, id);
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
        let c = combat::create_card(cx.g, id);
        CardPileCmd::add(cx, c, PileType::Draw, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

/// `OstyCmd.Summon` with no source.
fn summon(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| OstyCmd::summon(cx, Dec::from_i32(n), None).map(|_| ()));
}

fn osty(sim: &Sim) -> CreatureId {
    sim.g.osty().expect("an Osty")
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
        let ups: Vec<u8> = s.g.combat().discard.iter().map(|c| s.g.card(*c).upgrade).collect();
        assert_eq!(ups, vec![up, up]);
        let clone = s.g.combat().discard[0];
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
    assert_eq!(s.g.combat().pets.len(), 1);
}

#[test]
fn summon_revives_a_dead_osty() {
    let mut s = with_osty(CardId::Bodyguard, 0, 3);
    let o = osty(&s);
    hurt(&mut s, o, 3);
    assert!(s.g.is_osty_missing());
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
        assert!(s.g.combat().draw.iter().all(|c| s.g.card(*c).upgrade == up));
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Dirge]);
        // Three summons are recorded.
        let n = s.g.history().iter().filter(|e| matches!(e.kind, HistoryKind::Summoned { .. })).count();
        assert_eq!(n, 3);
    }
    // X = 0: nothing happens.
    let mut s = solo(CardId::Dirge, 0);
    energy(&mut s, 0);
    go(&mut s, CardId::Dirge);
    assert!(s.g.osty().is_none());
    assert!(pile_ids(&s, PileType::Draw).is_empty());
}

#[test]
fn invoke_summons_and_gives_energy_next_turn() {
    for (up, n) in [(0, 2), (1, 3)] {
        let mut s = played(CardId::Invoke, up);
        assert_eq!(power(&s, P, PowerId::SummonNextTurnPower), n);
        assert_eq!(power(&s, P, PowerId::EnergyNextTurnPower), n);
        assert!(s.g.osty().is_none());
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
        assert!(s.g.is_osty_missing());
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
    assert!(s.g.is_osty_missing());
    let s = played(CardId::Sacrifice, 0);
    assert_eq!(block(&s, P), 0);
    let s = solo(CardId::Sacrifice, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Sacrifice)), 0);
}
