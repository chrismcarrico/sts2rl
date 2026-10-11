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
        cx.combat_mut().energy = n;
        Ok(())
    });
}

fn set_stars(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().stars = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().energy
}

fn stars(sim: &Sim) -> i32 {
    sim.g.combat().stars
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
    sim.g.combat().pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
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

fn top_of_draw(sim: &mut Sim, id: CardId) -> CardUid {
    put(sim, id, PileType::Draw)
}

fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
}

fn gain_stars(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| PlayerCmd::gain_stars(cx, Dec::from_i32(n)));
}

fn forge(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| ForgeCmd::forge(cx, Dec::from_i32(n), None).map(|_| ()));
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
        assert_eq!(s.g.combat().draw.len(), 3);
        for c in s.g.combat().draw.clone() {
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
        assert_eq!(s.g.combat().hand.len(), 10);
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
    assert_eq!(s.g.combat().hand.len(), 0);
    pick_card(&mut s, CardId::Venerate);
    pick_card(&mut s, CardId::Glow);
    // The two chosen cards plus the normal draw of 5.
    assert_eq!(s.g.combat().hand.len(), 7);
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
        assert_eq!(s.g.card(s.g.combat().draw[0]).id, DEF);
        assert_eq!(s.g.combat().draw.len(), 5 - n + 1);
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
    assert_eq!(s.g.combat().hand.len(), 4);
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
    assert_eq!(s.g.combat().hand.len(), 4);
    // One colorless card: copied without asking (upgrade state included).
    let col = colorless()[0];
    let mut s = solo(CardId::HeirloomHammer, 0);
    let orig = give(&mut s, col, 1);
    go(&mut s, CardId::HeirloomHammer);
    assert_eq!(count_in(&s, PileType::Hand, col), 2);
    let copy = s.g.combat().hand.iter().copied().find(|c| s.g.card(*c).id == col && *c != orig).unwrap();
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
    s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
    assert_eq!(cost(&s, k), 4);
    s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
    assert_eq!(cost(&s, k), 3);
    // It lasts for the combat: draw it again.
    s.with_cx(|cx| CardPileCmd::add(cx, k, PileType::Draw, CardPilePosition::Top, None).map(|_| ()));
    s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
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
        s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
        assert_eq!(s.g.card(k).var_int(Var::Damage), base + inc);
        s.with_cx(|cx| CardPileCmd::add(cx, k, PileType::Draw, CardPilePosition::Top, None).map(|_| ()));
        s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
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
    s.with_cx(|cx| CardPileCmd::draw_one(cx).map(|_| ()));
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
