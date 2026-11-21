//! Package `regent`: Regent cards, the powers only they use, their relics and potions.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, hook, vars, CardCmd, CardFactory, CardPileCmd, CreatureCmd, Dec, ForgeCmd, PlayerCmd, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendRegent;
const STRIKE: CardId = CardId::StrikeRegent;
const BLADE: CardId = CardId::SovereignBlade;

// ------------------------------------------------------------------ helpers

fn energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().pcs[0].energy = n;
        Ok(())
    });
}

fn set_stars(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().pcs[0].stars = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].energy
}

fn stars(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].stars
}

/// A fight with 20 energy and 20 stars on turn 1 (so costs never get in the way).
fn start(seed: &str, deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game(seed, CharacterId::Regent, deck, relics);
    fight(&mut s, monsters);
    energy(&mut s, 20);
    set_stars(&mut s, 20);
    s
}

/// `card` plus four Defends in hand against one Big Dummy.
fn solo(c: CardId, up: u8) -> Sim {
    start("RG", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
}

/// `card` plus four Defends in hand against two Big Dummies.
fn duo(c: CardId, up: u8) -> Sim {
    start("RG", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY])
}

/// `card` plus two Strikes and two Defends.
fn mixed(c: CardId, up: u8) -> Sim {
    start("RG", &[(c, up), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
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

/// Puts a fresh card into a pile without the "generated" hooks.
fn put(sim: &mut Sim, id: CardId, pile: PileType) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add(cx, c, pile, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn top_of_draw(sim: &mut Sim, id: CardId) -> CardUid {
    put(sim, id, PileType::Draw)
}

fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
}

fn gain_stars(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| PlayerCmd::gain_stars(cx, PlayerId::P0, Dec::from_i32(n)));
}

fn forge(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| ForgeCmd::forge(cx, PlayerId::P0, Dec::from_i32(n), None).map(|_| ()));
}

/// Damage dealt to the first Big Dummy by playing `c` from a `solo` hand.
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

fn cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost(&sim.g, c)
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

/// Sovereign Blades in hand (what a Forge leaves behind while `SovereignBlade` itself is unported).
fn blades(sim: &Sim) -> usize {
    count_in(sim, PileType::Hand, BLADE)
}

/// A card's canonical var at an upgrade level.
fn var_of(c: CardId, up: u8, key: Var) -> i32 {
    let s = solo(c, up);
    let u = find(&s, PileType::Hand, c);
    s.g.card(u).var_int(key)
}

fn has_kw(sim: &Sim, c: CardUid, k: Keywords) -> bool {
    card::has_keyword(&sim.g, c, k)
}

fn colorless() -> Vec<CardId> {
    CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool)
}

fn star_cost(c: CardId) -> i32 {
    c.def().star_cost as i32
}

// ------------------------------------------------------------------ cards: A..K

#[test]
fn basics() {
    assert_eq!(dealt(STRIKE, 0), 6);
    assert_eq!(dealt(STRIKE, 1), 9);
    assert_eq!(block(&played(DEF, 0), P), 5);
    let mut s = start("RG", &[(DEF, 1), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)], &[], &[DUMMY]);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 8);
    // Fractional case: Weak on the player (6 * 0.75 = 4.5 -> 4), Frail (5 * 0.75 = 3.75 -> 3).
    let mut s = solo(STRIKE, 0);
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 4);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 3);
}

#[test]
fn alignment_spends_stars_for_energy() {
    assert_eq!(star_cost(CardId::Alignment), 3);
    let s = played(CardId::Alignment, 0);
    assert_eq!((en(&s), stars(&s)), (22, 17));
    assert_eq!(en(&played(CardId::Alignment, 1)), 23);
}

#[test]
fn alignment_needs_stars() {
    let mut s = solo(CardId::Alignment, 0);
    set_stars(&mut s, 2);
    let u = find(&s, PileType::Hand, CardId::Alignment);
    assert!(!card::can_play(&s.g, u));
    set_stars(&mut s, 3);
    assert!(card::can_play(&s.g, u));
}

#[test]
fn arsenal_and_power() {
    let mut s = played(CardId::Arsenal, 0);
    assert_eq!(power(&s, P, PowerId::ArsenalPower), 1);
    give(&mut s, CardId::Debris, 0);
    give(&mut s, CardId::Debris, 0);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
    // A card that merely changes piles is not "generated".
    put(&mut s, STRIKE, PileType::Hand);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
    // Upgrade adds Innate.
    let s = solo(CardId::Arsenal, 1);
    assert!(has_kw(&s, find(&s, PileType::Hand, CardId::Arsenal), Keywords::INNATE));
    let s = solo(CardId::Arsenal, 0);
    assert!(!has_kw(&s, find(&s, PileType::Hand, CardId::Arsenal), Keywords::INNATE));
}

#[test]
fn astral_pulse_hits_all_twice() {
    for (up, dmg) in [(0, 12), (1, 16)] {
        let mut s = duo(CardId::AstralPulse, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::AstralPulse);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
        assert_eq!(stars(&s), 17);
    }
}

#[test]
fn beat_into_shape() {
    assert_eq!(dealt(CardId::BeatIntoShape, 0), 5);
    assert_eq!(dealt(CardId::BeatIntoShape, 1), 7);
    // CalculatedForge = 5 + 5 * (powered hits on the target this turn); the play then subtracts its own hit.
    let mut s = mixed(CardId::BeatIntoShape, 0);
    let e = e0(&s);
    let u = find(&s, PileType::Hand, CardId::BeatIntoShape);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedForge, Some(e)), Dec::from_i32(5));
    go(&mut s, STRIKE);
    go(&mut s, STRIKE);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedForge, Some(e)), Dec::from_i32(15));
    // Hits on another creature or unpowered damage do not count.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, e, Dec::from_i32(1), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedForge, None), Dec::from_i32(5));
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedForge, Some(e)), Dec::from_i32(15));
    go(&mut s, CardId::BeatIntoShape);
    assert_eq!(blades(&s), 1);
    // Upgraded: 7 + 7 per hit.
    let mut s = mixed(CardId::BeatIntoShape, 1);
    let u = find(&s, PileType::Hand, CardId::BeatIntoShape);
    go(&mut s, STRIKE);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedForge, Some(e0(&s))), Dec::from_i32(14));
    // Hits from an earlier turn do not count.
    end_turns(&mut s, 1);
    let u = s.g.combat().all_cards.iter().copied().find(|c| s.g.card(*c).id == CardId::BeatIntoShape).unwrap();
    if s.g.card(u).pile.is_combat_pile() {
        assert!(vars::calculate(&s.g, u, Var::CalculatedForge, Some(e0(&s))) == Dec::from_i32(7));
    }
}

#[test]
fn begone_transforms_a_chosen_card() {
    for up in [0u8, 1] {
        let mut s = mixed(CardId::Begone, up);
        go(&mut s, CardId::Begone);
        let (req, _) = s.pending_choice().expect("a choice");
        assert_eq!(req.cards.len(), 4);
        pick_card(&mut s, STRIKE);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
        let m = find(&s, PileType::Hand, CardId::MinionStrike);
        assert_eq!(s.g.card(m).upgrade, up);
    }
}

#[test]
fn big_bang() {
    let mut s = solo(CardId::BigBang, 0);
    top_of_draw(&mut s, STRIKE);
    go(&mut s, CardId::BigBang);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
    assert_eq!((stars(&s), en(&s)), (21, 21));
    assert_eq!(blades(&s), 1);
    assert_eq!(var_of(CardId::BigBang, 0, Var::Forge), 5);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::BigBang), 1);
    let s = solo(CardId::BigBang, 1);
    assert!(has_kw(&s, find(&s, PileType::Hand, CardId::BigBang), Keywords::INNATE));
}

#[test]
fn black_hole_and_power() {
    assert_eq!(power(&played(CardId::BlackHole, 1), P, PowerId::BlackHolePower), 4);
    let mut s = start("RG", &[(CardId::BlackHole, 0), (CardId::Venerate, 0), (CardId::CloakOfStars, 0), (DEF, 0), (STRIKE, 0)], &[], &[DUMMY, DUMMY]);
    go(&mut s, CardId::BlackHole);
    assert_eq!(power(&s, P, PowerId::BlackHolePower), 3);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    // Gaining stars: 3 to every enemy.
    go(&mut s, CardId::Venerate);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (3, 3));
    // Spending stars on a card: 3 more.
    go(&mut s, CardId::CloakOfStars);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (6, 6));
    // A card without a star cost does nothing.
    go(&mut s, DEF);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (6, 6));
    // The damage is unpowered: Strength does not add to it.
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    gain_stars(&mut s, 1);
    assert_eq!(ha - hp(&s, a), 9);
    // Losing or gaining zero stars does not trigger.
    gain_stars(&mut s, 0);
    assert_eq!(ha - hp(&s, a), 9);
}

#[test]
fn bombardment_replays_itself_from_the_exhaust_pile() {
    assert_eq!(dealt(CardId::Bombardment, 0), 18);
    assert_eq!(dealt(CardId::Bombardment, 1), 24);
    let mut s = solo(CardId::Bombardment, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Bombardment);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Bombardment), 1);
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 36);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::Bombardment), 1);
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 54);
}

#[test]
fn bulwark() {
    let s = played(CardId::Bulwark, 0);
    assert_eq!((block(&s, P), blades(&s)), (12, 1));
    assert_eq!(block(&played(CardId::Bulwark, 1), P), 15);
    assert_eq!((var_of(CardId::Bulwark, 0, Var::Forge), var_of(CardId::Bulwark, 1, Var::Forge)), (10, 13));
}

#[test]
fn bundle_of_joy_generates_distinct_colorless_cards() {
    for (up, n) in [(0u8, 3usize), (1, 4)] {
        let mut s = solo(CardId::BundleOfJoy, up);
        let before = s.g.rngs[Stream::CombatCardGeneration as usize].counter();
        go(&mut s, CardId::BundleOfJoy);
        let new: Vec<CardId> = hand_ids(&s).into_iter().filter(|c| *c != DEF).collect();
        assert_eq!(new.len(), n);
        let pool = colorless();
        assert!(new.iter().all(|c| pool.contains(c)));
        let mut d = new.clone();
        d.sort_by_key(|c| *c as usize);
        d.dedup();
        assert_eq!(d.len(), n, "distinct");
        assert!(s.g.rngs[Stream::CombatCardGeneration as usize].counter() > before);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::BundleOfJoy), 1);
    }
}

#[test]
fn celestial_might() {
    assert_eq!(dealt(CardId::CelestialMight, 0), 18);
    assert_eq!(dealt(CardId::CelestialMight, 1), 24);
}

#[test]
fn charge_transforms_draw_pile_cards() {
    for up in [0u8, 1] {
        let mut s = solo(CardId::Charge, up);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, CardId::Venerate);
        go(&mut s, CardId::Charge);
        let (req, _) = s.pending_choice().expect("a choice");
        assert_eq!((req.cards.len(), req.min, req.max), (3, 2, 2));
        pick_card(&mut s, CardId::Venerate);
        pick_card(&mut s, STRIKE);
        assert_eq!(count_in(&s, PileType::Draw, CardId::MinionDiveBomb), 2);
        assert_eq!(count_in(&s, PileType::Draw, STRIKE), 1);
        assert_eq!(s.g.combat().pcs[0].draw.len(), 3);
        for c in s.g.combat().pcs[0].draw.clone() {
            if s.g.card(c).id == CardId::MinionDiveBomb {
                assert_eq!(s.g.card(c).upgrade, up);
            }
        }
    }
}

#[test]
fn child_of_the_stars_and_power() {
    assert_eq!(power(&played(CardId::ChildOfTheStars, 1), P, PowerId::ChildOfTheStarsPower), 3);
    let mut s = start("RG", &[(CardId::ChildOfTheStars, 0), (CardId::Alignment, 0), (CardId::CloakOfStars, 0), (DEF, 0), (STRIKE, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::ChildOfTheStars);
    assert_eq!(power(&s, P, PowerId::ChildOfTheStarsPower), 2);
    // 3 stars spent: 2 * 3 block. Unpowered: Frail does not reduce it.
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, CardId::Alignment);
    assert_eq!(block(&s, P), 6);
    // No stars spent, no block.
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn cloak_of_stars() {
    let s = played(CardId::CloakOfStars, 0);
    assert_eq!((block(&s, P), stars(&s)), (7, 19));
    assert_eq!(block(&played(CardId::CloakOfStars, 1), P), 10);
}

#[test]
fn collision_course() {
    assert_eq!(dealt(CardId::CollisionCourse, 0), 11);
    assert_eq!(dealt(CardId::CollisionCourse, 1), 15);
    assert_eq!(count_in(&played(CardId::CollisionCourse, 0), PileType::Hand, CardId::Debris), 1);
}

#[test]
fn star_attacks_with_weak_and_vulnerable() {
    // (card, star cost, damage, upgraded damage, weak/vulnerable)
    for (c, sc, d0, d1, n) in [(CardId::Comet, 5, 33, 44, 3), (CardId::FallingStar, 2, 8, 12, 1), (CardId::GammaBlast, 3, 13, 18, 2)] {
        assert_eq!(star_cost(c), sc);
        assert_eq!(dealt(c, 0), d0, "{c:?}");
        assert_eq!(dealt(c, 1), d1, "{c:?}+");
        let s = played(c, 0);
        let e = e0(&s);
        assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (n, n), "{c:?}");
        assert_eq!(stars(&s), 20 - sc);
    }
    // Vulnerable is applied after the hit: a second attack gets the bonus (6 * 1.5).
    let mut s = mixed(CardId::FallingStar, 0);
    let e = e0(&s);
    go(&mut s, CardId::FallingStar);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 9);
}

#[test]
fn conqueror_and_power() {
    let mut s = solo(CardId::Conqueror, 0);
    let e = e0(&s);
    go(&mut s, CardId::Conqueror);
    assert_eq!((blades(&s), power(&s, e, PowerId::ConquerorPower)), (1, 1));
    assert_eq!((var_of(CardId::Conqueror, 0, Var::Forge), var_of(CardId::Conqueror, 1, Var::Forge)), (3, 5));
    let blade = find(&s, PileType::Hand, BLADE);
    let def = find(&s, PileType::Hand, DEF);
    let md = |s: &Sim, props: ValueProp, src: Option<CardUid>, t: CreatureId| {
        hook::modify_damage(&s.g, Some(t), Some(P), Dec::from_i32(10), props, src, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0
    };
    assert_eq!(md(&s, ValueProp::MOVE, Some(blade), e), Dec::from_i32(20));
    assert_eq!(md(&s, ValueProp::MOVE, Some(def), e), Dec::from_i32(10));
    assert_eq!(md(&s, ValueProp::MOVE, None, e), Dec::from_i32(10));
    assert_eq!(md(&s, ValueProp::UNPOWERED, Some(blade), e), Dec::from_i32(10));
    assert_eq!(md(&s, ValueProp::MOVE, Some(blade), P), Dec::from_i32(10));
    // Ticks down at the end of its owner's side's turn.
    end_turns(&mut s, 1);
    assert_eq!(power(&s, e, PowerId::ConquerorPower), 0);
}

#[test]
fn conqueror_power_lasts_through_the_players_turn() {
    let mut s = solo(CardId::Conqueror, 0);
    let e = e0(&s);
    apply_by_player(&mut s, e, PowerId::ConquerorPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, e, PowerId::ConquerorPower), 1);
}

#[test]
fn convergence() {
    for (up, st) in [(0u8, 1), (1, 2)] {
        let mut s = played(CardId::Convergence, up);
        assert_eq!(power(&s, P, PowerId::RetainHandPower), 1);
        assert_eq!(power(&s, P, PowerId::EnergyNextTurnPower), 1);
        assert_eq!(power(&s, P, PowerId::StarNextTurnPower), st);
        let before = stars(&s);
        end_turns(&mut s, 1);
        assert_eq!(stars(&s) - before, st);
        assert_eq!(power(&s, P, PowerId::StarNextTurnPower), 0);
    }
}

#[test]
fn cosmic_indifference() {
    assert_eq!(block(&played(CardId::CosmicIndifference, 1), P), 9);
    // One card in the discard pile: taken without asking.
    let mut s = mixed(CardId::CosmicIndifference, 0);
    go(&mut s, STRIKE);
    go(&mut s, CardId::CosmicIndifference);
    assert_eq!(block(&s, P), 6);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![STRIKE]);
    // Two: the player chooses.
    let mut s = mixed(CardId::CosmicIndifference, 0);
    go(&mut s, STRIKE);
    go(&mut s, DEF);
    let b = block(&s, P);
    go(&mut s, CardId::CosmicIndifference);
    assert!(s.pending_choice().is_some());
    pick_card(&mut s, DEF);
    assert_eq!(block(&s, P) - b, 6);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![DEF]);
    assert_eq!(count_in(&s, PileType::Discard, STRIKE), 1);
    // Empty discard pile: just the block.
    let s = played(CardId::CosmicIndifference, 0);
    assert!(s.pending_choice().is_none());
    assert_eq!(block(&s, P), 6);
}

#[test]
fn crash_landing_fills_the_hand_with_debris() {
    for (up, dmg) in [(0u8, 21), (1, 26)] {
        let mut s = duo(CardId::CrashLanding, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::CrashLanding);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
        assert_eq!(s.g.combat().pcs[0].hand.len(), 10);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Debris), 6);
    }
}

#[test]
fn crescent_spear_counts_star_cards() {
    // 8 + 2 per card with a star cost (itself included).
    assert_eq!(dealt(CardId::CrescentSpear, 0), 10);
    assert_eq!(dealt(CardId::CrescentSpear, 1), 11);
    let mut s = start("RG", &[(CardId::CrescentSpear, 0), (CardId::CloakOfStars, 0), (CardId::Stardust, 0), (DEF, 0), (STRIKE, 0)], &[], &[DUMMY]);
    // Cards in other piles count too.
    put(&mut s, CardId::Comet, PileType::Discard);
    put(&mut s, CardId::Comet, PileType::Exhaust);
    put(&mut s, CardId::Alignment, PileType::Draw);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::CrescentSpear);
    // Spear, Cloak, Stardust (X star cost), 2 Comets, Alignment = 6.
    assert_eq!(h - hp(&s, e), 8 + 2 * 6);
}

#[test]
fn crush_under() {
    for (up, dmg, loss) in [(0u8, 7, 1), (1, 8, 2)] {
        let mut s = duo(CardId::CrushUnder, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::CrushUnder);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
        assert_eq!((power(&s, a, PowerId::CrushUnderPower), power(&s, b, PowerId::CrushUnderPower)), (loss, loss));
        assert_eq!(power(&s, a, PowerId::StrengthPower), -loss);
    }
}

#[test]
fn decisions_decisions_plays_a_skill_three_times() {
    assert_eq!(star_cost(CardId::DecisionsDecisions), 6);
    let mut s = mixed(CardId::DecisionsDecisions, 0);
    for _ in 0..4 {
        top_of_draw(&mut s, CardId::Debris);
    }
    go(&mut s, CardId::DecisionsDecisions);
    // Drew 3; only the two Defends are playable skills.
    assert_eq!(count_in(&s, PileType::Hand, CardId::Debris), 3);
    let (req, _) = s.pending_choice().expect("a choice");
    assert!(req.cards.iter().all(|c| s.g.card(*c).id == DEF));
    assert_eq!(req.cards.len(), 2);
    pick_card(&mut s, DEF);
    assert_eq!(block(&s, P), 15);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::DecisionsDecisions), 1);
    assert_eq!(stars(&s), 14);
    // Upgraded draws 5.
    let mut s = solo(CardId::DecisionsDecisions, 1);
    for _ in 0..6 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::DecisionsDecisions);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 5);
}

#[test]
fn devastate() {
    assert_eq!(star_cost(CardId::Devastate), 4);
    assert_eq!(dealt(CardId::Devastate, 0), 30);
    assert_eq!(dealt(CardId::Devastate, 1), 40);
}

#[test]
fn dying_star() {
    assert_eq!(star_cost(CardId::DyingStar), 3);
    for (up, n) in [(0u8, 9), (1, 11)] {
        let mut s = duo(CardId::DyingStar, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::DyingStar);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (n, n));
        assert_eq!((power(&s, a, PowerId::DyingStarPower), power(&s, b, PowerId::DyingStarPower)), (n, n));
    }
    let s = solo(CardId::DyingStar, 0);
    assert!(has_kw(&s, find(&s, PileType::Hand, CardId::DyingStar), Keywords::ETHEREAL));
}

#[test]
fn foregone_conclusion_and_power() {
    assert_eq!(power(&played(CardId::ForegoneConclusion, 1), P, PowerId::ForegoneConclusionPower), 3);
    let mut deck = vec![(CardId::ForegoneConclusion, 0)];
    deck.extend([(DEF, 0); 4]);
    let mut s = start("RG", &deck, &[], &[DUMMY]);
    for _ in 0..8 {
        top_of_draw(&mut s, STRIKE);
    }
    top_of_draw(&mut s, CardId::Venerate);
    top_of_draw(&mut s, CardId::Glow);
    go(&mut s, CardId::ForegoneConclusion);
    assert_eq!(power(&s, P, PowerId::ForegoneConclusionPower), 2);
    s.step(Action::EndTurn);
    let (req, _) = s.pending_choice().expect("a choice before the hand draw");
    assert_eq!((req.min, req.max, req.pile), (2, 2, PileType::Draw));
    assert_eq!(s.g.combat().pcs[0].hand.len(), 0);
    pick_card(&mut s, CardId::Venerate);
    pick_card(&mut s, CardId::Glow);
    // The two chosen cards plus the normal draw of 5.
    assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
    assert_eq!((count_in(&s, PileType::Hand, CardId::Venerate), count_in(&s, PileType::Hand, CardId::Glow)), (1, 1));
    assert_eq!(power(&s, P, PowerId::ForegoneConclusionPower), 0);
}

#[test]
fn furnace_and_power() {
    assert_eq!(power(&played(CardId::Furnace, 1), P, PowerId::FurnacePower), 7);
    let mut s = played(CardId::Furnace, 0);
    assert_eq!((power(&s, P, PowerId::FurnacePower), blades(&s)), (5, 0));
    end_turns(&mut s, 1);
    assert_eq!(blades(&s), 1);
    // The existing blade is reused: no second one while it is not exhausted.
    end_turns(&mut s, 1);
    let all: usize = ALL_PILES.iter().map(|p| count_in(&s, *p, BLADE)).sum();
    assert_eq!(all, 1);
}

#[test]
fn gather_light() {
    let s = played(CardId::GatherLight, 0);
    assert_eq!((block(&s, P), stars(&s)), (8, 21));
    assert_eq!(block(&played(CardId::GatherLight, 1), P), 11);
}

#[test]
fn genesis_and_power() {
    for (up, n) in [(0u8, 2), (1, 3)] {
        let mut s = played(CardId::Genesis, up);
        assert_eq!(power(&s, P, PowerId::GenesisPower), n);
        end_turns(&mut s, 1);
        assert_eq!(stars(&s), 20 + n);
        end_turns(&mut s, 1);
        assert_eq!(stars(&s), 20 + 2 * n);
    }
}

#[test]
fn glimmer_draws_then_puts_one_back() {
    for (up, n) in [(0u8, 3usize), (1, 4)] {
        let mut s = solo(CardId::Glimmer, up);
        for _ in 0..5 {
            top_of_draw(&mut s, STRIKE);
        }
        go(&mut s, CardId::Glimmer);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), n);
        pick_card(&mut s, DEF);
        assert_eq!(count_in(&s, PileType::Hand, DEF), 3);
        assert_eq!(s.g.card(s.g.combat().pcs[0].draw[0]).id, DEF);
        assert_eq!(s.g.combat().pcs[0].draw.len(), 5 - n + 1);
    }
}

#[test]
fn glitterstream() {
    for (up, b, next) in [(0u8, 11, 5), (1, 13, 7)] {
        let s = played(CardId::Glitterstream, up);
        assert_eq!((block(&s, P), power(&s, P, PowerId::BlockNextTurnPower)), (b, next));
    }
    // The next-turn block goes through the block modifiers now (Dexterity +2, Frail x0.75).
    let mut s = solo(CardId::Glitterstream, 0);
    apply_power(&mut s, P, PowerId::DexterityPower, 2);
    go(&mut s, CardId::Glitterstream);
    assert_eq!((block(&s, P), power(&s, P, PowerId::BlockNextTurnPower)), (13, 7));
    let mut s = solo(CardId::Glitterstream, 0);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, CardId::Glitterstream);
    // 11 * 0.75 = 8.25 -> 8; 5 * 0.75 = 3.75 -> 3.
    assert_eq!((block(&s, P), power(&s, P, PowerId::BlockNextTurnPower)), (8, 3));
}

#[test]
fn glow() {
    for (up, st) in [(0u8, 1), (1, 2)] {
        let mut s = solo(CardId::Glow, up);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, STRIKE);
        go(&mut s, CardId::Glow);
        assert_eq!(stars(&s), 20 + st);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), 1);
        assert_eq!(power(&s, P, PowerId::DrawCardsNextTurnPower), 1);
    }
}

#[test]
fn guards_transforms_any_number_of_cards() {
    for up in [0u8, 1] {
        let mut s = mixed(CardId::Guards, up);
        go(&mut s, CardId::Guards);
        let (req, _) = s.pending_choice().expect("a choice");
        assert_eq!((req.min, req.max), (0, 4));
        pick_card(&mut s, STRIKE);
        pick_card(&mut s, DEF);
        s.step(Action::Confirm);
        assert_eq!(count_in(&s, PileType::Hand, CardId::MinionSacrifice), 2);
        assert_eq!((count_in(&s, PileType::Hand, STRIKE), count_in(&s, PileType::Hand, DEF)), (1, 1));
        let m = find(&s, PileType::Hand, CardId::MinionSacrifice);
        assert_eq!(s.g.card(m).upgrade, up);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::Guards), 1);
    }
    // Choosing nothing is allowed.
    let mut s = mixed(CardId::Guards, 0);
    go(&mut s, CardId::Guards);
    s.step(Action::Confirm);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MinionSacrifice), 0);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 4);
}

#[test]
fn guiding_star() {
    assert_eq!(star_cost(CardId::GuidingStar), 2);
    for (up, dmg, n) in [(0u8, 12, 2usize), (1, 13, 3)] {
        let mut s = solo(CardId::GuidingStar, up);
        for _ in 0..4 {
            top_of_draw(&mut s, STRIKE);
        }
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::GuidingStar);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), n);
    }
}

#[test]
fn multiplayer_only_cards_are_not_in_the_pool() {
    let pool = CardFactory::unlocked_cards(CardPoolId::RegentCardPool);
    assert!(!pool.contains(&CardId::HammerTime));
    assert!(!pool.contains(&CardId::Largesse));
    assert!(pool.contains(&CardId::Bulwark));
}

#[test]
fn hammer_time_and_power() {
    // Not obtainable in single player; the card still applies its power, which then has nobody to share a Forge with.
    let mut s = solo(STRIKE, 0);
    give(&mut s, CardId::HammerTime, 0);
    go(&mut s, CardId::HammerTime);
    assert_eq!(power(&s, P, PowerId::HammerTimePower), 1);
    forge(&mut s, 5);
    assert_eq!(blades(&s), 1);
}

#[test]
fn heavenly_drill() {
    for (up, e, dmg) in [(0u8, 3, 24), (0, 4, 64), (0, 5, 80), (1, 2, 20), (1, 4, 80), (0, 0, 0)] {
        let mut s = solo(CardId::HeavenlyDrill, up);
        energy(&mut s, e);
        let t = e0(&s);
        let h = hp(&s, t);
        go(&mut s, CardId::HeavenlyDrill);
        assert_eq!(h - hp(&s, t), dmg, "up {up} energy {e}");
        assert_eq!(en(&s), 0);
    }
}

#[test]
fn hegemony() {
    for (up, dmg, e) in [(0u8, 15, 2), (1, 18, 3)] {
        let mut s = solo(CardId::Hegemony, up);
        let t = e0(&s);
        let h = hp(&s, t);
        go(&mut s, CardId::Hegemony);
        assert_eq!(h - hp(&s, t), dmg);
        assert_eq!(power(&s, P, PowerId::EnergyNextTurnPower), e);
    }
}

#[test]
fn heirloom_hammer_copies_a_colorless_card() {
    assert_eq!(dealt(CardId::HeirloomHammer, 0), 20);
    assert_eq!(dealt(CardId::HeirloomHammer, 1), 25);
    // No colorless card in hand: no choice.
    let s = played(CardId::HeirloomHammer, 0);
    assert!(s.pending_choice().is_none());
    assert_eq!(s.g.combat().pcs[0].hand.len(), 4);
    // One colorless card: copied without asking (upgrade state included).
    let col = colorless()[0];
    let mut s = solo(CardId::HeirloomHammer, 0);
    let orig = give(&mut s, col, 1);
    go(&mut s, CardId::HeirloomHammer);
    assert_eq!(count_in(&s, PileType::Hand, col), 2);
    let copy = s.g.combat().pcs[0].hand.iter().copied().find(|c| s.g.card(*c).id == col && *c != orig).unwrap();
    assert_eq!(s.g.card(copy).upgrade, 1);
    assert!(s.g.card(copy).is_clone());
    // Two candidates: only the colorless ones are offered. A token (Minion Strike) counts as
    // colorless, a status (Debris) does not, nor does an event card drawn with a class frame (Clash).
    let mut s = solo(CardId::HeirloomHammer, 0);
    give(&mut s, col, 0);
    give(&mut s, CardId::MinionStrike, 0);
    give(&mut s, CardId::Debris, 0);
    give(&mut s, CardId::Clash, 0);
    go(&mut s, CardId::HeirloomHammer);
    let (req, _) = s.pending_choice().expect("a choice");
    assert_eq!(req.cards.len(), 2);
    pick_card(&mut s, CardId::MinionStrike);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MinionStrike), 2);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Debris), 1);
}

#[test]
fn hidden_cache() {
    for (up, n) in [(0u8, 3), (1, 4)] {
        let mut s = played(CardId::HiddenCache, up);
        assert_eq!((stars(&s), power(&s, P, PowerId::StarNextTurnPower)), (21, n));
        end_turns(&mut s, 1);
        assert_eq!(stars(&s), 21 + n);
    }
}

#[test]
fn i_am_invincible() {
    assert_eq!(block(&played(CardId::IAmInvincible, 0), P), 10);
    assert_eq!(block(&played(CardId::IAmInvincible, 1), P), 13);
    // On top of the draw pile when the turn ends: it plays itself.
    let deck = [(DEF, 0); 5];
    let mut s = start("RG", &deck, &[], &[MonsterId::SingleAttackMoveMonster]);
    let c = top_of_draw(&mut s, CardId::IAmInvincible);
    s.drain_events();
    let h = player_hp(&s);
    s.step(Action::EndTurn);
    let ev = s.drain_events();
    assert!(ev.iter().any(|e| matches!(e, LogEvent::BlockGained { target, amount: 10 } if *target == P)), "{ev:?}");
    assert!(ev.iter().any(|e| matches!(e, LogEvent::CardPlayed { card, .. } if *card == c)));
    assert_eq!(player_hp(&s), h);
    // Not on top: nothing happens and the attack lands.
    let mut s = start("RG", &deck, &[], &[MonsterId::SingleAttackMoveMonster]);
    top_of_draw(&mut s, CardId::IAmInvincible);
    top_of_draw(&mut s, STRIKE);
    let h = player_hp(&s);
    s.step(Action::EndTurn);
    assert_eq!(player_hp(&s), h - 1);
}

#[test]
fn kingly_kick_gets_cheaper_when_drawn() {
    assert_eq!(dealt(CardId::KinglyKick, 0), 27);
    assert_eq!(dealt(CardId::KinglyKick, 1), 35);
    // Drawn in the opening hand: already one cheaper.
    let s = solo(CardId::KinglyKick, 0);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::KinglyKick)), 3);
    let mut s = solo(STRIKE, 0);
    let k = top_of_draw(&mut s, CardId::KinglyKick);
    top_of_draw(&mut s, STRIKE);
    assert_eq!(cost(&s, k), 4);
    // Drawing another card does nothing.
    s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
    assert_eq!(cost(&s, k), 4);
    s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
    assert_eq!(cost(&s, k), 3);
    // It lasts for the combat: draw it again.
    s.with_cx(|cx| CardPileCmd::add(cx, k, PileType::Draw, CardPilePosition::Top, None).map(|_| ()));
    s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
    assert_eq!(cost(&s, k), 2);
    end_turns(&mut s, 1);
    assert!(cost(&s, k) <= 2);
}

#[test]
fn kingly_punch_grows_when_drawn() {
    // Drawn once in the opening hand: 8 + 4 and 10 + 6.
    assert_eq!(dealt(CardId::KinglyPunch, 0), 12);
    assert_eq!(dealt(CardId::KinglyPunch, 1), 16);
    for (up, base, inc) in [(0u8, 8, 4), (1, 10, 6)] {
        let mut s = solo(STRIKE, 0);
        let k = top_of_draw(&mut s, CardId::KinglyPunch);
        for _ in 0..up {
            s.with_cx(|cx| {
                CardCmd::upgrade(cx.g, k);
                Ok(())
            });
        }
        s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
        assert_eq!(s.g.card(k).var_int(Var::Damage), base + inc);
        s.with_cx(|cx| CardPileCmd::add(cx, k, PileType::Draw, CardPilePosition::Top, None).map(|_| ()));
        s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
        assert_eq!(s.g.card(k).var_int(Var::Damage), base + 2 * inc);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::KinglyPunch);
        assert_eq!(h - hp(&s, e), base + 2 * inc);
    }
}

#[test]
fn kingly_punch_keeps_its_bonus_when_downgraded() {
    let mut s = solo(STRIKE, 0);
    let k = top_of_draw(&mut s, CardId::KinglyPunch);
    s.with_cx(|cx| {
        CardCmd::upgrade(cx.g, k);
        Ok(())
    });
    s.with_cx(|cx| CardPileCmd::draw_one(cx, PlayerId::P0).map(|_| ()));
    assert_eq!(s.g.card(k).var_int(Var::Damage), 16);
    s.with_cx(|cx| {
        CardCmd::downgrade(cx.g, k);
        Ok(())
    });
    // Base 8 again, plus the 6 already gained.
    assert_eq!(s.g.card(k).var_int(Var::Damage), 14);
    assert_eq!(s.g.card(k).var_int(Var::Increase), 4);
}

#[test]
fn knockout_blow_gains_stars_on_a_kill() {
    assert_eq!(dealt(CardId::KnockoutBlow, 0), 30);
    assert_eq!(dealt(CardId::KnockoutBlow, 1), 38);
    assert_eq!(stars(&played(CardId::KnockoutBlow, 0)), 20);
    let deck = [(CardId::KnockoutBlow, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut s = start("RG", &deck, &[], &[MonsterId::TenHpMonster, DUMMY]);
    go(&mut s, CardId::KnockoutBlow);
    assert_eq!(stars(&s), 25);
}

#[test]
fn know_thy_place() {
    let s = played(CardId::KnowThyPlace, 0);
    let e = e0(&s);
    assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (1, 1));
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::KnowThyPlace), 1);
    let s = played(CardId::KnowThyPlace, 1);
    assert_eq!(count_in(&s, PileType::Discard, CardId::KnowThyPlace), 1);
}

// ------------------------------------------------------------------ cards: L..W

#[test]
fn lunar_blast_hits_once_per_skill_played() {
    for (up, per) in [(0u8, 4), (1, 5)] {
        let mut s = solo(CardId::LunarBlast, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, DEF);
        go(&mut s, DEF);
        go(&mut s, CardId::LunarBlast);
        assert_eq!(h - hp(&s, e), 2 * per);
    }
    // No skill played: no hits at all.
    assert_eq!(dealt(CardId::LunarBlast, 0), 0);
    // Attacks do not count, and neither do last turn's skills.
    let mut s = start("RG", &[(CardId::LunarBlast, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, STRIKE);
    go(&mut s, DEF);
    let u = find(&s, PileType::Hand, CardId::LunarBlast);
    assert_eq!(vars::calculate_int(&s.g, u, Var::CalculatedHits, None), 1);
    end_turns(&mut s, 1);
    if s.g.card(u).pile == PileType::Hand {
        assert_eq!(vars::calculate_int(&s.g, u, Var::CalculatedHits, None), 0);
    }
}

#[test]
fn make_it_so_returns_after_every_third_skill() {
    assert_eq!(dealt(CardId::MakeItSo, 0), 6);
    assert_eq!(dealt(CardId::MakeItSo, 1), 9);
    let mut s = solo(CardId::MakeItSo, 0);
    go(&mut s, CardId::MakeItSo);
    assert_eq!(count_in(&s, PileType::Discard, CardId::MakeItSo), 1);
    go(&mut s, DEF);
    go(&mut s, DEF);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MakeItSo), 0);
    go(&mut s, DEF);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MakeItSo), 1);
    // Attacks are not counted.
    let mut s = start("RG", &[(CardId::MakeItSo, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::MakeItSo);
    go(&mut s, DEF);
    go(&mut s, DEF);
    go(&mut s, STRIKE);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MakeItSo), 0);
    go(&mut s, DEF);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MakeItSo), 1);
}

#[test]
fn make_it_so_stays_put_while_in_hand() {
    let mut s = solo(CardId::MakeItSo, 0);
    go(&mut s, DEF);
    go(&mut s, DEF);
    go(&mut s, DEF);
    assert_eq!(count_in(&s, PileType::Hand, CardId::MakeItSo), 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 2);
}

#[test]
fn manifest_authority() {
    for (up, b) in [(0u8, 7), (1, 8)] {
        let mut s = solo(CardId::ManifestAuthority, up);
        go(&mut s, CardId::ManifestAuthority);
        assert_eq!(block(&s, P), b);
        let new: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id != DEF).collect();
        assert_eq!(new.len(), 1);
        assert!(colorless().contains(&s.g.card(new[0]).id));
        assert_eq!(s.g.card(new[0]).upgrade, up);
    }
}

#[test]
fn meteor_shower() {
    assert_eq!(star_cost(CardId::MeteorShower), 2);
    for (up, dmg) in [(0u8, 14), (1, 21)] {
        let mut s = duo(CardId::MeteorShower, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::MeteorShower);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
        for e in [a, b] {
            assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (2, 2));
        }
    }
}

#[test]
fn monarchs_gaze_and_power() {
    let s = solo(CardId::MonarchsGaze, 0);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::MonarchsGaze)), 2);
    let s = solo(CardId::MonarchsGaze, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::MonarchsGaze)), 1);
    let mut s = start("RG", &[(CardId::MonarchsGaze, 0), (STRIKE, 0), (CardId::AstralPulse, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
    go(&mut s, CardId::MonarchsGaze);
    assert_eq!(power(&s, P, PowerId::MonarchsGazePower), 1);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    go(&mut s, STRIKE);
    assert_eq!((power(&s, a, PowerId::MonarchsGazeStrengthDownPower), power(&s, b, PowerId::MonarchsGazeStrengthDownPower)), (1, 0));
    // Once per hit: two hits on each enemy.
    go(&mut s, CardId::AstralPulse);
    assert_eq!((power(&s, a, PowerId::MonarchsGazeStrengthDownPower), power(&s, b, PowerId::MonarchsGazeStrengthDownPower)), (3, 2));
    // Unpowered damage does not count.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, b, Dec::from_i32(1), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert_eq!(power(&s, b, PowerId::MonarchsGazeStrengthDownPower), 2);
}

#[test]
fn monologue_and_power() {
    let mut s = mixed(CardId::Monologue, 0);
    go(&mut s, CardId::Monologue);
    assert_eq!(power(&s, P, PowerId::MonologuePower), 1);
    // The Monologue play itself is not counted.
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    go(&mut s, DEF);
    go(&mut s, STRIKE);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
    let p = s.g.get_power(P, PowerId::MonologuePower).unwrap();
    assert_eq!(sts2::core::registry::power_b(PowerId::MonologuePower).display_amount(&s.g, p), 2);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    assert_eq!(power(&s, P, PowerId::MonologuePower), 0);
    // Upgrade adds Retain.
    let s = solo(CardId::Monologue, 1);
    assert!(has_kw(&s, find(&s, PileType::Hand, CardId::Monologue), Keywords::RETAIN));
}

#[test]
fn monologue_instances_stack_separately() {
    let mut s = start("RG", &[(CardId::Monologue, 0), (CardId::Monologue, 0), (DEF, 0), (DEF, 0), (STRIKE, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Monologue);
    go(&mut s, CardId::Monologue);
    assert_eq!(s.g.get_power_instances(P, PowerId::MonologuePower).len(), 2);
    // The second Monologue was a card play for the first instance.
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
    go(&mut s, DEF);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 3);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    assert!(s.g.get_power_instances(P, PowerId::MonologuePower).is_empty());
}

#[test]
fn neutron_aegis_parry_patter_terraforming() {
    assert_eq!(star_cost(CardId::NeutronAegis), 5);
    assert_eq!(power(&played(CardId::NeutronAegis, 0), P, PowerId::PlatingPower), 8);
    assert_eq!(power(&played(CardId::NeutronAegis, 1), P, PowerId::PlatingPower), 11);
    assert_eq!(power(&played(CardId::Parry, 0), P, PowerId::ParryPower), 10);
    assert_eq!(power(&played(CardId::Parry, 1), P, PowerId::ParryPower), 14);
    let s = played(CardId::Patter, 0);
    assert_eq!((block(&s, P), power(&s, P, PowerId::VigorPower)), (8, 2));
    let s = played(CardId::Patter, 1);
    assert_eq!((block(&s, P), power(&s, P, PowerId::VigorPower)), (10, 3));
    assert_eq!(power(&played(CardId::Terraforming, 0), P, PowerId::VigorPower), 6);
    assert_eq!(power(&played(CardId::Terraforming, 1), P, PowerId::VigorPower), 8);
}

#[test]
fn orbit_and_power() {
    let s = solo(CardId::Orbit, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::Orbit)), 1);
    let mut s = start("RG", &[(CardId::Orbit, 0), (CardId::Bulwark, 0), (CardId::Glitterstream, 0), (CardId::Prophesize, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Orbit);
    assert_eq!((power(&s, P, PowerId::OrbitPower), en(&s)), (1, 18));
    let p = s.g.get_power(P, PowerId::OrbitPower).unwrap();
    let shown = |s: &Sim| sts2::core::registry::power_b(PowerId::OrbitPower).display_amount(&s.g, p);
    assert_eq!(shown(&s), 4);
    go(&mut s, CardId::Bulwark);
    assert_eq!((en(&s), shown(&s)), (16, 2));
    go(&mut s, CardId::Glitterstream);
    // 4 energy spent: +1.
    assert_eq!((en(&s), shown(&s)), (15, 4));
    go(&mut s, DEF);
    assert_eq!((en(&s), shown(&s)), (14, 3));
    // 5 spent so far (Orbit's own cost was paid before the power existed); 2 more is still short of 8.
    go(&mut s, CardId::Prophesize);
    assert_eq!((en(&s), shown(&s)), (12, 1));
}

#[test]
fn orbit_power_can_trigger_twice_at_once() {
    let mut s = solo(CardId::HeavenlyDrill, 0);
    apply_by_player(&mut s, P, PowerId::OrbitPower, 2);
    energy(&mut s, 9);
    go(&mut s, CardId::HeavenlyDrill);
    // 9 spent: two thresholds, 2 energy each.
    assert_eq!(en(&s), 4);
}

#[test]
fn pale_blue_dot_and_power() {
    for (up, extra) in [(0u8, 1usize), (1, 2)] {
        // Five cards played: draw more next turn.
        let mut s = solo(CardId::PaleBlueDot, up);
        for _ in 0..10 {
            top_of_draw(&mut s, STRIKE);
        }
        go(&mut s, CardId::PaleBlueDot);
        assert_eq!(power(&s, P, PowerId::PaleBlueDotPower), extra as i32);
        for _ in 0..4 {
            go(&mut s, DEF);
        }
        end_turns(&mut s, 1);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 5 + extra);
        // Nothing played that turn: the normal draw.
        end_turns(&mut s, 1);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    }
    // Four cards are not enough.
    let mut s = solo(CardId::PaleBlueDot, 0);
    for _ in 0..10 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::PaleBlueDot);
    for _ in 0..3 {
        go(&mut s, DEF);
    }
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
}

#[test]
fn particle_wall_block() {
    assert_eq!(star_cost(CardId::ParticleWall), 2);
    let s = played(CardId::ParticleWall, 0);
    assert_eq!((block(&s, P), stars(&s)), (9, 18));
    assert_eq!(block(&played(CardId::ParticleWall, 1), P), 12);
    // It returns to the hand instead of being discarded.
    assert_eq!(count_in_pile(&s, PileType::Hand, CardId::ParticleWall), 1);
    assert_eq!(count_in_pile(&s, PileType::Discard, CardId::ParticleWall), 0);
}

#[test]
fn photon_cut() {
    for (up, dmg, n) in [(0u8, 10, 1usize), (1, 13, 2)] {
        let mut s = solo(CardId::PhotonCut, up);
        for _ in 0..3 {
            top_of_draw(&mut s, STRIKE);
        }
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::PhotonCut);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), n);
        pick_card(&mut s, DEF);
        assert_eq!(s.g.card(s.g.combat().pcs[0].draw[0]).id, DEF);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 4 + n - 1);
    }
}

#[test]
fn pillar_of_creation_and_power() {
    assert_eq!(power(&played(CardId::PillarOfCreation, 1), P, PowerId::PillarOfCreationPower), 4);
    let mut s = played(CardId::PillarOfCreation, 0);
    assert_eq!(power(&s, P, PowerId::PillarOfCreationPower), 3);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    give(&mut s, CardId::Debris, 0);
    assert_eq!(block(&s, P), 3);
    give(&mut s, CardId::Debris, 0);
    assert_eq!(block(&s, P), 6);
    put(&mut s, STRIKE, PileType::Hand);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn prophesize() {
    for (up, n) in [(0u8, 6usize), (1, 9)] {
        let mut s = solo(CardId::Prophesize, up);
        for _ in 0..12 {
            top_of_draw(&mut s, STRIKE);
        }
        go(&mut s, CardId::Prophesize);
        // Hand limit is 10: 4 Defends + up to 6.
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), n.min(6));
    }
    let mut s = start("RG", &[(CardId::Prophesize, 1)], &[], &[DUMMY]);
    for _ in 0..12 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::Prophesize);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 9);
}

#[test]
fn quasar_offers_three_colorless_cards() {
    assert_eq!(star_cost(CardId::Quasar), 2);
    for up in [0u8, 1] {
        let mut s = solo(CardId::Quasar, up);
        go(&mut s, CardId::Quasar);
        let (req, _) = s.pending_choice().expect("a choice");
        let opts = req.cards.clone();
        assert_eq!(opts.len(), 3);
        assert!(req.can_skip);
        let pool = colorless();
        assert!(opts.iter().all(|c| pool.contains(&s.g.card(*c).id) && s.g.card(*c).upgrade == up));
        let chosen = s.g.card(opts[1]).id;
        s.step(Action::Select { idx: 1 });
        assert_eq!(count_in(&s, PileType::Hand, chosen), 1);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    }
    // Skipping adds nothing.
    let mut s = solo(CardId::Quasar, 0);
    go(&mut s, CardId::Quasar);
    s.step(Action::Skip);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 4);
}

#[test]
fn radiate_hits_once_per_star_gained_this_turn() {
    for (up, per) in [(0u8, 3), (1, 4)] {
        let mut s = start("RG", &[(CardId::Radiate, up), (CardId::Venerate, 0), (CardId::GatherLight, 0), (CardId::Alignment, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Venerate);
        go(&mut s, CardId::GatherLight);
        // Spending stars is a negative entry and is ignored.
        go(&mut s, CardId::Alignment);
        go(&mut s, CardId::Radiate);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (3 * per, 3 * per));
    }
    assert_eq!(dealt(CardId::Radiate, 0), 0);
}

#[test]
fn refine_blade_seeking_edge_the_smith_wrought_in_war() {
    let s = played(CardId::RefineBlade, 0);
    assert_eq!((blades(&s), power(&s, P, PowerId::EnergyNextTurnPower)), (1, 1));
    assert_eq!((var_of(CardId::RefineBlade, 0, Var::Forge), var_of(CardId::RefineBlade, 1, Var::Forge)), (9, 13));
    let s = played(CardId::SeekingEdge, 0);
    assert_eq!((blades(&s), power(&s, P, PowerId::SeekingEdgePower)), (1, 1));
    assert_eq!((var_of(CardId::SeekingEdge, 0, Var::Forge), var_of(CardId::SeekingEdge, 1, Var::Forge)), (7, 11));
    let s = played(CardId::TheSmith, 0);
    assert_eq!((blades(&s), stars(&s)), (1, 16));
    assert_eq!((var_of(CardId::TheSmith, 0, Var::Forge), var_of(CardId::TheSmith, 1, Var::Forge)), (30, 40));
    assert_eq!(dealt(CardId::WroughtInWar, 0), 7);
    assert_eq!(dealt(CardId::WroughtInWar, 1), 9);
    assert_eq!(blades(&played(CardId::WroughtInWar, 0)), 1);
    assert_eq!((var_of(CardId::WroughtInWar, 0, Var::Forge), var_of(CardId::WroughtInWar, 1, Var::Forge)), (7, 9));
}

#[test]
fn reflect_and_power() {
    assert_eq!(star_cost(CardId::Reflect), 3);
    assert_eq!(block(&played(CardId::Reflect, 1), P), 20);
    let deck = [(CardId::Reflect, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut s = start("RG", &deck, &[], &[MonsterId::SingleAttackMoveMonster]);
    go(&mut s, CardId::Reflect);
    assert_eq!((block(&s, P), power(&s, P, PowerId::ReflectPower)), (15, 1));
    let e = e0(&s);
    let (h, ph) = (hp(&s, e), player_hp(&s));
    end_turns(&mut s, 1);
    // The 1 blocked damage is dealt back; the power then ticks down at the start of the player's turn.
    assert_eq!((h - hp(&s, e), player_hp(&s)), (1, ph));
    assert_eq!(power(&s, P, PowerId::ReflectPower), 0);
    end_turns(&mut s, 1);
    assert_eq!(h - hp(&s, e), 1);
}

#[test]
fn reflect_power_ignores_unblocked_and_unpowered_damage() {
    let mut s = start("RG", &[(DEF, 0); 5], &[], &[MonsterId::SingleAttackMoveMonster]);
    apply_by_player(&mut s, P, PowerId::ReflectPower, 2);
    let e = e0(&s);
    let h = hp(&s, e);
    // No block: nothing is reflected.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(3), ValueProp::MOVE, Some(e), None).map(|_| ()));
    assert_eq!(hp(&s, e), h);
    s.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(5), ValueProp::UNPOWERED, None).map(|_| ()));
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(2), ValueProp::UNPOWERED, Some(e), None).map(|_| ()));
    assert_eq!(hp(&s, e), h);
    // Partly blocked powered attack: only the blocked part (3 left) comes back.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(7), ValueProp::MOVE, Some(e), None).map(|_| ()));
    assert_eq!(h - hp(&s, e), 3);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::ReflectPower), 1);
}

#[test]
fn resonance() {
    assert_eq!(star_cost(CardId::Resonance), 3);
    for (up, n) in [(0u8, 1), (1, 2)] {
        let mut s = duo(CardId::Resonance, up);
        go(&mut s, CardId::Resonance);
        assert_eq!(power(&s, P, PowerId::StrengthPower), n);
        assert_eq!((power(&s, enemy(&s, 0), PowerId::StrengthPower), power(&s, enemy(&s, 1), PowerId::StrengthPower)), (-1, -1));
    }
}

#[test]
fn royal_gamble_and_venerate() {
    let s = played(CardId::RoyalGamble, 0);
    assert_eq!(stars(&s), 20 - 5 + 9);
    assert_eq!(count_in(&s, PileType::Exhaust, CardId::RoyalGamble), 1);
    let s = solo(CardId::RoyalGamble, 1);
    assert!(has_kw(&s, find(&s, PileType::Hand, CardId::RoyalGamble), Keywords::RETAIN));
    assert_eq!(stars(&played(CardId::Venerate, 0)), 22);
    assert_eq!(stars(&played(CardId::Venerate, 1)), 23);
}

#[test]
fn royalties_power_amount() {
    assert_eq!(power(&played(CardId::Royalties, 0), P, PowerId::RoyaltiesPower), 30);
    assert_eq!(power(&played(CardId::Royalties, 1), P, PowerId::RoyaltiesPower), 40);
    assert!(!CardId::Royalties.def().gen_in_combat);
}

#[test]
fn royalties_power_adds_a_gold_reward_in_a_run() {
    use sts2::core::run::types::Reward;
    sts2::init();
    let mut s = Sim::new_run("ROYAL", CharacterId::Regent, 0);
    let mut guard = 0;
    while !s.in_combat() {
        let a = s.legal_actions()[0];
        s.step(a);
        guard += 1;
        assert!(guard < 200, "never reached a combat");
    }
    apply_by_player(&mut s, P, PowerId::RoyaltiesPower, 30);
    apply_by_player(&mut s, P, PowerId::RoyaltiesPower, 10);
    // Finish the fight through a real card play so the room flow (rewards) runs.
    let last = s.with_cx(|cx| {
        let enemies = cx.enemies();
        for &e in &enemies[1..] {
            CreatureCmd::kill(cx, e, true)?;
        }
        cx.creature_mut(enemies[0]).hp = 1;
        cx.creature_mut(enemies[0]).block = 0;
        cx.combat_mut().pcs[0].energy = 5;
        Ok(enemies[0])
    });
    give(&mut s, STRIKE, 0);
    play(&mut s, STRIKE, Some(last));
    assert!(!s.in_combat());
    let offered = &s.g.run().offered_rewards;
    assert!(offered.iter().any(|r| matches!(r, Reward::Gold { amount: Some(40), .. })), "{offered:?}");
}

#[test]
fn seven_stars() {
    assert_eq!(star_cost(CardId::SevenStars), 7);
    let mut s = duo(CardId::SevenStars, 0);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::SevenStars)), 2);
    go(&mut s, CardId::SevenStars);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (49, 49));
    assert_eq!(stars(&s), 13);
    let s = solo(CardId::SevenStars, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::SevenStars)), 1);
    assert_eq!(dealt(CardId::SevenStars, 1), 49);
}

#[test]
fn shining_strike_returns_to_the_draw_pile() {
    assert_eq!(dealt(CardId::ShiningStrike, 0), 8);
    assert_eq!(dealt(CardId::ShiningStrike, 1), 11);
    let mut s = solo(CardId::ShiningStrike, 0);
    top_of_draw(&mut s, STRIKE);
    go(&mut s, CardId::ShiningStrike);
    assert_eq!(stars(&s), 22);
    assert_eq!(s.g.card(s.g.combat().pcs[0].draw[0]).id, CardId::ShiningStrike);
    assert_eq!(count_in(&s, PileType::Discard, CardId::ShiningStrike), 0);
    assert_eq!(s.g.combat().pcs[0].draw.len(), 2);
}

#[test]
fn solar_strike() {
    assert_eq!(dealt(CardId::SolarStrike, 0), 9);
    assert_eq!(dealt(CardId::SolarStrike, 1), 10);
    assert_eq!(stars(&played(CardId::SolarStrike, 0)), 21);
    assert_eq!(stars(&played(CardId::SolarStrike, 1)), 22);
}

#[test]
fn spectrum_shift_and_power() {
    let s = solo(CardId::SpectrumShift, 0);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::SpectrumShift)), 2);
    let s = solo(CardId::SpectrumShift, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::SpectrumShift)), 1);
    let mut s = solo(CardId::SpectrumShift, 0);
    for _ in 0..12 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::SpectrumShift);
    assert_eq!(power(&s, P, PowerId::SpectrumShiftPower), 1);
    let pool = colorless();
    for _ in 0..2 {
        end_turns(&mut s, 1);
        // One colorless card, then the normal draw of 5.
        assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
        assert_eq!(hand_ids(&s).iter().filter(|c| pool.contains(c)).count(), 1);
        assert!(pool.contains(&s.g.card(s.g.combat().pcs[0].hand[0]).id), "generated before the hand draw");
    }
    // Stacked: two distinct cards.
    apply_by_player(&mut s, P, PowerId::SpectrumShiftPower, 1);
    end_turns(&mut s, 1);
    // (Earlier generated cards may be drawn again, so only look at the two new ones in front.)
    let got = hand_ids(&s);
    assert_eq!(got.len(), 7);
    assert!(pool.contains(&got[0]) && pool.contains(&got[1]));
    assert_ne!(got[0], got[1]);
}

#[test]
fn spoils_of_battle() {
    let mut s = solo(CardId::SpoilsOfBattle, 0);
    for _ in 0..3 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::SpoilsOfBattle);
    assert_eq!((blades(&s), count_in(&s, PileType::Hand, STRIKE)), (1, 2));
    assert_eq!((var_of(CardId::SpoilsOfBattle, 0, Var::Forge), var_of(CardId::SpoilsOfBattle, 1, Var::Forge)), (5, 8));
}

#[test]
fn stardust_spends_all_stars() {
    for (up, per) in [(0u8, 5), (1, 7)] {
        let mut s = solo(CardId::Stardust, up);
        set_stars(&mut s, 3);
        let e = e0(&s);
        let h = hp(&s, e);
        let before = s.g.rngs[Stream::CombatTargets as usize].counter();
        go(&mut s, CardId::Stardust);
        assert_eq!(h - hp(&s, e), 3 * per);
        assert_eq!(stars(&s), 0);
        // One random target per hit.
        assert_eq!(s.g.rngs[Stream::CombatTargets as usize].counter() - before, 3);
    }
    // Spread over two enemies: 4 hits in total.
    let mut s = duo(CardId::Stardust, 0);
    set_stars(&mut s, 4);
    let total = hp(&s, enemy(&s, 0)) + hp(&s, enemy(&s, 1));
    go(&mut s, CardId::Stardust);
    assert_eq!(total - hp(&s, enemy(&s, 0)) - hp(&s, enemy(&s, 1)), 20);
}

#[test]
fn summon_forth_fetches_the_blade() {
    let mut s = solo(CardId::SummonForth, 0);
    forge(&mut s, 1);
    let blade = find(&s, PileType::Hand, BLADE);
    s.with_cx(|cx| CardPileCmd::add(cx, blade, PileType::Discard, CardPilePosition::Top, None).map(|_| ()));
    assert_eq!(blades(&s), 0);
    go(&mut s, CardId::SummonForth);
    assert_eq!(s.g.card(blade).pile, PileType::Hand);
    assert_eq!(blades(&s), 1);
    // Also out of the exhaust pile (the Forge then makes no new blade for the hand... it is already there).
    let mut s = solo(CardId::SummonForth, 0);
    forge(&mut s, 1);
    let blade = find(&s, PileType::Hand, BLADE);
    s.with_cx(|cx| CardCmd::exhaust(cx, blade, false));
    go(&mut s, CardId::SummonForth);
    assert_eq!(s.g.card(blade).pile, PileType::Hand);
    assert_eq!(blades(&s), 1);
    // No blade anywhere: the Forge creates one.
    assert_eq!(blades(&played(CardId::SummonForth, 0)), 1);
    assert_eq!((var_of(CardId::SummonForth, 0, Var::Forge), var_of(CardId::SummonForth, 1, Var::Forge)), (8, 11));
}

#[test]
fn supermassive_counts_generated_cards() {
    assert_eq!(dealt(CardId::Supermassive, 0), 5);
    for (up, per) in [(0u8, 3), (1, 4)] {
        let mut s = solo(CardId::Supermassive, up);
        give(&mut s, CardId::Debris, 0);
        give(&mut s, CardId::Debris, 0);
        // A card that only moves is not generated.
        put(&mut s, STRIKE, PileType::Discard);
        end_turns(&mut s, 1);
        // Generated cards count for the whole combat.
        let u = s.g.combat().all_cards.iter().copied().find(|c| s.g.card(*c).id == CardId::Supermassive).unwrap();
        s.with_cx(|cx| CardPileCmd::add(cx, u, PileType::Hand, CardPilePosition::Top, None).map(|_| ()));
        energy(&mut s, 5);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Supermassive);
        assert_eq!(h - hp(&s, e), 5 + 2 * per);
    }
}

#[test]
fn sword_sage_and_power() {
    let s = solo(CardId::SwordSage, 0);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::SwordSage)), 2);
    let s = solo(CardId::SwordSage, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::SwordSage)), 1);
    // An existing blade gains a replay when the power is applied, and again when it stacks.
    let mut s = solo(CardId::SwordSage, 0);
    forge(&mut s, 1);
    let blade = find(&s, PileType::Hand, BLADE);
    assert_eq!(s.g.card(blade).base_replay_count, 0);
    go(&mut s, CardId::SwordSage);
    assert_eq!(power(&s, P, PowerId::SwordSagePower), 1);
    assert_eq!(s.g.card(blade).base_replay_count, 1);
    apply_by_player(&mut s, P, PowerId::SwordSagePower, 2);
    assert_eq!(s.g.card(blade).base_replay_count, 3);
    // Other cards are untouched.
    assert_eq!(s.g.card(find(&s, PileType::Hand, DEF)).base_replay_count, 0);
    // Another power changing does nothing.
    apply_by_player(&mut s, P, PowerId::StrengthPower, 2);
    assert_eq!(s.g.card(blade).base_replay_count, 3);
    // Removing the power takes the replays away.
    s.with_cx(|cx| PowerCmd::remove_by_id(cx, P, PowerId::SwordSagePower));
    assert_eq!(s.g.card(blade).base_replay_count, 0);
}

#[test]
fn sword_sage_power_applies_to_a_blade_forged_later() {
    let mut s = played(CardId::SwordSage, 0);
    apply_by_player(&mut s, P, PowerId::SwordSagePower, 1);
    forge(&mut s, 1);
    let blade = find(&s, PileType::Hand, BLADE);
    assert_eq!(s.g.card(blade).base_replay_count, 2);
    // A clone copies the count and is skipped by the hook.
    let copy = s.with_cx(|cx| {
        let c = card::create_clone(cx.g, blade);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    });
    assert_eq!(s.g.card(copy).base_replay_count, 2);
}

#[test]
fn the_sealed_throne_and_power() {
    assert_eq!(star_cost(CardId::TheSealedThrone), 3);
    let s = solo(CardId::TheSealedThrone, 0);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::TheSealedThrone)), 1);
    let s = solo(CardId::TheSealedThrone, 1);
    assert_eq!(cost(&s, find(&s, PileType::Hand, CardId::TheSealedThrone)), 0);
    let mut s = start("RG", &[(CardId::TheSealedThrone, 0), (CardId::CloakOfStars, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::TheSealedThrone);
    assert_eq!((power(&s, P, PowerId::TheSealedThronePower), stars(&s)), (1, 17));
    go(&mut s, DEF);
    assert_eq!(stars(&s), 18);
    go(&mut s, STRIKE);
    assert_eq!(stars(&s), 19);
    // A star card pays 1 and gets 1 back.
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(stars(&s), 19);
    apply_by_player(&mut s, P, PowerId::TheSealedThronePower, 2);
    go(&mut s, DEF);
    assert_eq!(stars(&s), 22);
}

#[test]
fn tyranny_and_power() {
    let s = solo(CardId::Tyranny, 1);
    assert!(has_kw(&s, find(&s, PileType::Hand, CardId::Tyranny), Keywords::INNATE));
    let mut s = solo(CardId::Tyranny, 0);
    for _ in 0..12 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::Tyranny);
    assert_eq!(power(&s, P, PowerId::TyrannyPower), 1);
    s.step(Action::EndTurn);
    // Draw 6, then exhaust one of them.
    let (req, _) = s.pending_choice().expect("an exhaust choice");
    assert_eq!((req.cards.len(), req.min, req.max, req.prompt), (6, 1, 1, sts2::core::exec::Prompt::Exhaust));
    s.step(Action::Select { idx: 0 });
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    assert_eq!(s.g.combat().pcs[0].exhaust.len(), 1);
}

#[test]
fn void_form_and_power() {
    let s = solo(CardId::VoidForm, 0);
    let u = find(&s, PileType::Hand, CardId::VoidForm);
    assert!(has_kw(&s, u, Keywords::ETHEREAL));
    assert_eq!(cost(&s, u), 3);
    let s = solo(CardId::VoidForm, 1);
    assert!(!has_kw(&s, find(&s, PileType::Hand, CardId::VoidForm), Keywords::ETHEREAL));
    assert_eq!(power(&played(CardId::VoidForm, 1), P, PowerId::VoidFormPower), 2);

    let deck = [(CardId::VoidForm, 0), (DEF, 0), (DEF, 0), (CardId::CloakOfStars, 0), (CardId::Comet, 0)];
    let mut s = start("RG", &deck, &[], &[DUMMY]);
    go(&mut s, CardId::VoidForm);
    assert_eq!(power(&s, P, PowerId::VoidFormPower), 2);
    // Playing it ends the turn.
    assert_eq!(s.g.combat().turn_number, 2);
    // Next turn: the first two cards are free, energy and stars alike.
    let d = find(&s, PileType::Hand, DEF);
    let comet = find(&s, PileType::Hand, CardId::Comet);
    assert_eq!((cost(&s, d), card::star_cost_with_modifiers(&s.g, comet)), (0, 0));
    let (e, st) = (en(&s), stars(&s));
    go(&mut s, DEF);
    go(&mut s, CardId::Comet);
    assert_eq!((en(&s), stars(&s)), (e, st));
    let d = find(&s, PileType::Hand, DEF);
    let cloak = find(&s, PileType::Hand, CardId::CloakOfStars);
    assert_eq!((cost(&s, d), card::star_cost_with_modifiers(&s.g, cloak)), (1, 1));
    go(&mut s, DEF);
    assert_eq!(en(&s), e - 1);
    // And again the turn after.
    end_turns(&mut s, 1);
    let d = find(&s, PileType::Hand, DEF);
    assert_eq!(cost(&s, d), 0);
    // Stacking the power mid-turn switches the discount off until the next turn.
    apply_by_player(&mut s, P, PowerId::VoidFormPower, 1);
    assert_eq!(cost(&s, d), 1);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::VoidFormPower), 3);
    let d = find(&s, PileType::Hand, DEF);
    assert_eq!(cost(&s, d), 0);
}

#[test]
fn void_form_power_only_discounts_hand_and_play() {
    let mut s = solo(STRIKE, 0);
    apply_by_player(&mut s, P, PowerId::VoidFormPower, 1);
    let c = top_of_draw(&mut s, DEF);
    end_turns(&mut s, 1);
    let in_hand = s.g.combat().pcs[0].hand[0];
    assert_eq!(cost(&s, in_hand), 0);
    let elsewhere = ALL_PILES.iter().filter(|p| **p != PileType::Hand).flat_map(|p| s.g.combat().pcs[0].pile(*p).clone()).next();
    if let Some(o) = elsewhere {
        assert_eq!(cost(&s, o), s.g.card(o).def().cost as i32);
    }
    let _ = c;
}

// ------------------------------------------------------------------ potions

fn with_potion(p: PotionId) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("RGP", CharacterId::Regent);
    spec.deck = Some(vec![(DEF, 0); 5]);
    spec.relics = Some(vec![]);
    spec.potions = vec![p];
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, &[DUMMY]);
    s
}

#[test]
fn star_potion() {
    let mut s = with_potion(PotionId::StarPotion);
    assert_eq!(stars(&s), 0);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(stars(&s), 3);
}

#[test]
fn kings_courage() {
    let mut s = with_potion(PotionId::KingsCourage);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(blades(&s), 1);
    assert_eq!(s.g.potion_var(PotionId::KingsCourage, Var::Forge), Dec::from_i32(15));
}

#[test]
fn cosmic_concoction() {
    let mut s = with_potion(PotionId::CosmicConcoction);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    let pool = colorless();
    let new: Vec<CardUid> = s.g.combat().pcs[0].hand.iter().copied().filter(|c| s.g.card(*c).id != DEF).collect();
    assert_eq!(new.len(), 3);
    assert!(new.iter().all(|c| pool.contains(&s.g.card(*c).id) && (s.g.card(*c).upgrade == 1 || s.g.card(*c).def().max_upgrade == 0)));
    let mut ids: Vec<usize> = new.iter().map(|c| s.g.card(*c).id as usize).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3);
}

// ------------------------------------------------------------------ relics

fn relic_fight(relics: &[RelicId], deck: &[(CardId, u8)]) -> Sim {
    let mut s = game("RGR", CharacterId::Regent, deck, relics);
    fight(&mut s, &[DUMMY]);
    s
}

#[test]
fn divine_right_starts_combat_with_stars() {
    let s = relic_fight(&[RelicId::DivineRight], &[(DEF, 0); 5]);
    assert_eq!(stars(&s), 3);
    assert_eq!(stars(&relic_fight(&[], &[(DEF, 0); 5])), 0);
}

#[test]
fn fencing_manual_forges_on_turn_one_only() {
    let mut s = relic_fight(&[RelicId::FencingManual], &[(DEF, 0); 5]);
    assert_eq!(blades(&s), 1);
    assert_eq!(s.g.relic_var(RelicId::FencingManual, Var::Forge), Dec::from_i32(10));
    let blade = find(&s, PileType::Hand, BLADE);
    s.with_cx(|cx| CardCmd::exhaust(cx, blade, false));
    end_turns(&mut s, 1);
    // No Forge on turn 2: no replacement blade.
    assert_eq!(blades(&s), 0);
}

#[test]
fn galactic_dust_counts_stars_spent() {
    let deck = [(CardId::Comet, 0), (CardId::Devastate, 0), (CardId::Alignment, 0), (DEF, 0), (DEF, 0)];
    let mut s = relic_fight(&[RelicId::GalacticDust], &deck);
    energy(&mut s, 20);
    set_stars(&mut s, 20);
    let r = s.g.get_relic_of(PlayerId::P0, RelicId::GalacticDust).unwrap();
    let shown = |s: &Sim| sts2::core::registry::relic_b(RelicId::GalacticDust).display_amount(&s.g, r);
    go(&mut s, CardId::Comet);
    assert_eq!((block(&s, P), shown(&s)), (0, Some(5)));
    go(&mut s, CardId::Devastate);
    assert_eq!((block(&s, P), shown(&s)), (0, Some(9)));
    go(&mut s, CardId::Alignment);
    // 12 spent: 10 block, 2 carried over. Unpowered: Frail would not matter.
    assert_eq!((block(&s, P), shown(&s)), (10, Some(2)));
    // A big spend pays out once per full 10.
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    s.with_cx(|cx| hook::after_stars_spent(cx, PlayerId::P0, 25));
    assert_eq!((block(&s, P), shown(&s)), (30, Some(7)));
    // The counter persists between combats.
    assert_eq!(s.g.relic(r).unwrap().state[0], 7);
}

#[test]
fn lunar_pastry_gives_a_star_at_turn_end() {
    let mut s = relic_fight(&[RelicId::LunarPastry], &[(DEF, 0); 5]);
    assert_eq!(stars(&s), 0);
    end_turns(&mut s, 1);
    assert_eq!(stars(&s), 1);
    end_turns(&mut s, 2);
    assert_eq!(stars(&s), 3);
}

#[test]
fn mini_regent_gives_strength_once_per_turn() {
    let deck = [(CardId::CloakOfStars, 0), (CardId::CloakOfStars, 0), (CardId::CloakOfStars, 0), (DEF, 0), (DEF, 0)];
    let mut s = relic_fight(&[RelicId::MiniRegent], &deck);
    set_stars(&mut s, 20);
    go(&mut s, DEF);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
    end_turns(&mut s, 1);
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
    // Reset when the combat ends.
    let r = s.g.get_relic_of(PlayerId::P0, RelicId::MiniRegent).unwrap();
    assert_eq!(s.g.relic(r).unwrap().state[0], 1);
    s.with_cx(|cx| hook::after_combat_end(cx, &combat::room_info(cx.g)));
    assert_eq!(s.g.relic(r).unwrap().state[0], 0);
}

#[test]
fn orange_dough_adds_colorless_cards_on_turn_one() {
    let mut deck = vec![(DEF, 0); 12];
    deck.push((STRIKE, 0));
    let mut s = relic_fight(&[RelicId::OrangeDough], &deck);
    let pool = colorless();
    let got: Vec<CardId> = hand_ids(&s).into_iter().filter(|c| pool.contains(c)).collect();
    assert_eq!(got.len(), 2);
    assert_ne!(got[0], got[1]);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
}

#[test]
fn regalite_blocks_when_a_card_is_generated() {
    let mut s = relic_fight(&[RelicId::Regalite], &[(DEF, 0); 5]);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    give(&mut s, CardId::Debris, 0);
    assert_eq!(block(&s, P), 2);
    give(&mut s, CardId::Debris, 0);
    assert_eq!(block(&s, P), 4);
    put(&mut s, STRIKE, PileType::Hand);
    assert_eq!(block(&s, P), 4);
    // Not for cards the player did not create.
    s.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, CardId::Debris);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Discard, false, CardPilePosition::Bottom).map(|_| ())
    });
    assert_eq!(block(&s, P), 4);
}

#[test]
fn vitruvian_minion_doubles_minion_cards() {
    let mut s = relic_fight(&[RelicId::VitruvianMinion], &[(DEF, 0); 5]);
    let e = e0(&s);
    let ms = give(&mut s, CardId::MinionStrike, 0);
    let sac = give(&mut s, CardId::MinionSacrifice, 0);
    let d = find(&s, PileType::Hand, DEF);
    let dmg = |s: &Sim, src: Option<CardUid>| hook::modify_damage(&s.g, Some(e), Some(P), Dec::from_i32(7), ValueProp::MOVE, src, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0;
    let blk = |s: &Sim, src: Option<CardUid>| hook::modify_block(&s.g, P, Dec::from_i32(7), ValueProp::MOVE, src, None).0;
    assert_eq!((dmg(&s, Some(ms)), dmg(&s, Some(d)), dmg(&s, None)), (Dec::from_i32(14), Dec::from_i32(7), Dec::from_i32(7)));
    assert_eq!((blk(&s, Some(sac)), blk(&s, Some(d)), blk(&s, None)), (Dec::from_i32(14), Dec::from_i32(7), Dec::from_i32(7)));
    // With Weak: 7 * 0.75 * 2 = 10.5.
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    assert_eq!(dmg(&s, Some(ms)).trunc_i32(), 10);
    // Without the relic nothing is doubled.
    let mut s = relic_fight(&[], &[(DEF, 0); 5]);
    let ms = give(&mut s, CardId::MinionStrike, 0);
    assert_eq!(dmg(&s, Some(ms)), Dec::from_i32(7));
}

fn count_in_pile(s: &Sim, pile: PileType, id: CardId) -> usize {
    s.g.combat().pcs[0].pile(pile).iter().filter(|c| s.g.card(**c).id == id).count()
}
