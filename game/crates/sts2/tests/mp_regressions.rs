//! Co-op regressions found by playtesting: models that reacted to a teammate (or acted for player 0)
//! where the C# checks the owner.

use sts2::core::prelude::{CreatureCmd, Dec, PowerCmd, ValueProp};
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn spec(c: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId]) -> SandboxSpec {
    let mut s = SandboxSpec::new("MPREG", c);
    if !deck.is_empty() {
        s.deck = Some(deck.to_vec());
    }
    s.relics = Some(relics.to_vec());
    s
}

fn coop(a: SandboxSpec, b: SandboxSpec) -> Sim {
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    sim
}

fn play(sim: &mut Sim, p: PlayerId, id: CardId) {
    let legal = sim.legal_actions_for(p).to_vec();
    let a = legal
        .into_iter()
        .find(|a| matches!(a, Action::PlayCard { hand, .. } if sim.g.card(sim.g.pc(p).hand[*hand as usize]).id == id))
        .unwrap_or_else(|| panic!("{p:?} can play {id:?}"));
    sim.step_as(p, a);
}

fn power(sim: &Sim, c: CreatureId, id: PowerId) -> i32 {
    sim.g.power_amount(c, id)
}

#[test]
fn stars_spent_by_a_teammate_do_not_trigger_mini_regent_galactic_dust_or_child_of_the_stars() {
    let pulse = [(CardId::AstralPulse, 0); 8];
    let mut sim = coop(spec(CharacterId::Regent, &[], &[RelicId::MiniRegent, RelicId::GalacticDust]), spec(CharacterId::Regent, &pulse, &[]));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::ChildOfTheStarsPower, P0.creature(), Dec::from_i32(2), Some(P0.creature()), None).map(|_| ()));
    sim.g.pc_mut(P1).stars = 20;
    for _ in 0..4 {
        play(&mut sim, P1, CardId::AstralPulse);
    }
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 0);
}

#[test]
fn stars_spent_by_the_owner_still_trigger_them() {
    let pulse = [(CardId::AstralPulse, 0); 8];
    let mut sim = coop(spec(CharacterId::Regent, &pulse, &[RelicId::MiniRegent]), spec(CharacterId::Regent, &[], &[]));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::ChildOfTheStarsPower, P0.creature(), Dec::from_i32(2), Some(P0.creature()), None).map(|_| ()));
    sim.g.pc_mut(P0).stars = 20;
    play(&mut sim, P0, CardId::AstralPulse);
    assert!(sim.g.creature(P0.creature()).block > 0);
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 1);
}

#[test]
fn strangle_and_oblivion_ignore_a_teammates_card_plays() {
    let strikes = [(CardId::StrikeIronclad, 0); 8];
    for pw in [PowerId::StranglePower, PowerId::OblivionPower] {
        let mut sim = coop(spec(CharacterId::Silent, &strikes, &[]), spec(CharacterId::Ironclad, &strikes, &[]));
        let e = sim.g.combat().enemies[0];
        sim.with_cx(|cx| PowerCmd::apply(cx, pw, e, Dec::from_i32(3), Some(P0.creature()), None).map(|_| ()));
        let hp = sim.g.creature(e).hp;
        play(&mut sim, P1, CardId::StrikeIronclad);
        assert_eq!(hp - sim.g.creature(e).hp, 6, "{pw:?}: only the Strike's damage");
        assert_eq!(power(&sim, e, PowerId::DoomPower), 0, "{pw:?}");
        // The applier's own play does trigger it.
        let hp = sim.g.creature(e).hp;
        play(&mut sim, P0, CardId::StrikeIronclad);
        assert!(hp - sim.g.creature(e).hp > 6 || power(&sim, e, PowerId::DoomPower) > 0, "{pw:?} triggers on its applier's card");
    }
}

#[test]
fn necro_mastery_ignores_a_teammates_osty() {
    let mut sim = coop(spec(CharacterId::Necrobinder, &[], &[]), SandboxSpec::new("MPREG", CharacterId::Necrobinder));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::NecroMasteryPower, P0.creature(), Dec::from_i32(1), Some(P0.creature()), None).map(|_| ()));
    let e = sim.g.combat().enemies[0];
    let osty = *sim.g.pc(P1).pets.first().expect("P1 starts with Osty");
    let hp = sim.g.creature(e).hp;
    sim.with_cx(|cx| CreatureCmd::damage(cx, &[osty], Dec::from_i32(1), ValueProp::UNPOWERED | ValueProp::UNBLOCKABLE, Some(e), None).map(|_| ()));
    assert_eq!(hp, sim.g.creature(e).hp);
}

#[test]
fn each_osty_protects_its_own_player() {
    let mut sim = coop(SandboxSpec::new("MPREG", CharacterId::Necrobinder), SandboxSpec::new("MPREG", CharacterId::Necrobinder));
    let e = sim.g.combat().enemies[0];
    let (osty0, osty1) = (sim.g.osty_of(P0).expect("osty 0"), sim.g.osty_of(P1).expect("osty 1"));
    let (h0, h1) = (sim.g.creature(osty0).hp, sim.g.creature(osty1).hp);
    let hp1 = sim.g.creature(P1.creature()).hp;
    // An enemy attack on player 1 is taken by player 1's Osty.
    sim.with_cx(|cx| CreatureCmd::damage(cx, &[P1.creature()], Dec::from_i32(1), ValueProp::MOVE, Some(e), None).map(|_| ()));
    assert_eq!(sim.g.creature(P1.creature()).hp, hp1, "player 1 is shielded");
    assert_eq!(sim.g.creature(osty1).hp, h1 - 1, "by their own Osty");
    assert_eq!(sim.g.creature(osty0).hp, h0, "not by player 0's");
}

#[test]
fn kings_courage_thrown_at_a_teammate_forges_for_them() {
    let mut a = spec(CharacterId::Regent, &[], &[]);
    a.potions = vec![PotionId::KingsCourage];
    let mut sim = coop(a, spec(CharacterId::Regent, &[], &[]));
    let throw = sim
        .legal_actions_for(P0)
        .iter()
        .copied()
        .find(|a| matches!(a, Action::UsePotion { target: Some(t), .. } if *t == P1.creature()))
        .expect("King's Courage can be thrown at the teammate");
    sim.step_as(P0, throw);
    let blade = |p: PlayerId| sim.g.pc(p).hand.iter().any(|c| sim.g.card(*c).id == CardId::SovereignBlade);
    assert!(blade(P1), "the target forges");
    assert!(!blade(P0), "the thrower does not");
}

#[test]
fn supermassive_counts_only_its_owners_generated_cards() {
    let a = spec(CharacterId::Regent, &[(CardId::Supermassive, 0); 6], &[]);
    let b = spec(CharacterId::Silent, &[(CardId::BladeDance, 0); 6], &[]);
    let mut sim = coop(a, b);
    let e = sim.g.combat().enemies[0];
    play(&mut sim, P1, CardId::BladeDance);
    let hp = sim.g.creature(e).hp;
    play(&mut sim, P0, CardId::Supermassive);
    assert_eq!(hp - sim.g.creature(e).hp, 5, "the teammate's Shivs do not count");
}

#[test]
fn possess_strength_gives_each_player_back_what_was_taken_from_them() {
    sts2::init();
    // Two enemies: the fight goes on after the possessor dies.
    let mut sim = Sim::sandbox_coop(&[spec(CharacterId::Ironclad, &[], &[]), spec(CharacterId::Silent, &[], &[])]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy]));
    let e = sim.g.combat().enemies[0];
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::PossessStrengthPower, e, Dec::ONE, Some(e), None).map(|_| ()));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::StrengthPower, P1.creature(), Dec::from_i32(-2), Some(e), None).map(|_| ()));
    assert_eq!(power(&sim, P1.creature(), PowerId::StrengthPower), -2);
    sim.with_cx(|cx| CreatureCmd::kill(cx, e, true));
    assert_eq!(power(&sim, P1.creature(), PowerId::StrengthPower), 0, "player 1 gets theirs back");
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 0, "player 0 gets nothing");
}
