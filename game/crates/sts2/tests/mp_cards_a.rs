//! Co-op content pass, cards A (Ironclad, Silent, Defect and their powers, relics, potions, orbs):
//! the multiplayer-only cards acting on teammates, card-owner filters, player-hook owner filters.

mod common;

use common::*;
use sts2::core::prelude::{card, combat, AutoPlayType, CardCmd, CardPileCmd, Dec, PileType};
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const DUMMY: MonsterId = MonsterId::BigDummy;

/// Two players with simple decks (Strikes and Defends) in a fight against a dummy.
fn coop(seed: &str, a: CharacterId, b: CharacterId) -> Sim {
    sts2::init();
    let specs: Vec<SandboxSpec> = [a, b]
        .iter()
        .map(|&c| {
            let mut s = SandboxSpec::new(seed, c);
            s.relics = Some(Vec::new());
            s
        })
        .collect();
    let mut sim = Sim::sandbox_coop(&specs);
    sim.start_combat(SandboxCombat::Monsters(vec![DUMMY]));
    sim
}

/// A new card for player `p`, put into their hand.
fn give(sim: &mut Sim, p: PlayerId, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, p, id);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, sts2::core::prelude::CardPilePosition::Bottom)?;
        Ok(c)
    })
}

fn auto_play(sim: &mut Sim, c: CardUid, target: Option<CreatureId>) {
    sim.with_cx(|cx| CardCmd::auto_play(cx, c, target, AutoPlayType::Default, false));
}

fn energy(sim: &Sim, p: PlayerId) -> i32 {
    sim.g.pc(p).energy
}

/// The `PlayCard` action of player `p` for the card `c`, with its legal targets.
fn play_targets(sim: &mut Sim, p: PlayerId, c: CardUid) -> Vec<Option<CreatureId>> {
    let idx = sim.g.pc(p).hand.iter().position(|&h| h == c).expect("card in hand") as u8;
    sim.legal_actions_for(p)
        .iter()
        .filter_map(|a| match a {
            Action::PlayCard { hand, target } if *hand == idx => Some(*target),
            _ => None,
        })
        .collect()
}

// ------------------------------------------------------------------ multiplayer-only cards

#[test]
fn demonic_shield_costs_hp_and_gives_the_owners_block_to_a_teammate() {
    let mut sim = coop("MPA1", CharacterId::Ironclad, CharacterId::Silent);
    sim.g.creature_mut(P0.creature()).block = 7;
    let hp0 = sim.g.creature(P0.creature()).hp;
    let c = give(&mut sim, P0, CardId::DemonicShield);
    assert_eq!(play_targets(&mut sim, P0, c), vec![Some(P1.creature())], "AnyAlly: the teammate only");
    auto_play(&mut sim, c, Some(P1.creature()));
    assert_eq!(sim.g.creature(P0.creature()).hp, hp0 - 1, "1 unblockable HP loss for the owner");
    assert_eq!(sim.g.creature(P0.creature()).block, 7, "the owner keeps their block");
    assert_eq!(sim.g.creature(P1.creature()).block, 7, "the teammate gains the owner's block");
}

#[test]
fn tank_applies_tank_power_to_its_owner() {
    let mut sim = coop("MPA2", CharacterId::Ironclad, CharacterId::Silent);
    let c = give(&mut sim, P0, CardId::Tank);
    auto_play(&mut sim, c, None);
    assert_eq!(power(&sim, P0.creature(), PowerId::TankPower), 1);
    assert_eq!(power(&sim, P1.creature(), PowerId::TankPower), 0);
}

#[test]
fn flanking_and_sneaky_apply_their_powers() {
    let mut sim = coop("MPA3", CharacterId::Silent, CharacterId::Ironclad);
    let e = enemy(&sim, 0);
    let c = give(&mut sim, P0, CardId::Flanking);
    auto_play(&mut sim, c, Some(e));
    assert_eq!(power(&sim, e, PowerId::FlankingPower), 2);
    let c = give(&mut sim, P1, CardId::Sneaky);
    auto_play(&mut sim, c, None);
    assert_eq!(power(&sim, P1.creature(), PowerId::SneakyPower), 1, "on the card's owner");
    assert_eq!(power(&sim, P0.creature(), PowerId::SneakyPower), 0);
}

#[test]
fn energy_surge_gives_energy_to_every_living_player() {
    let mut sim = coop("MPA4", CharacterId::Defect, CharacterId::Silent);
    let (e0, e1) = (energy(&sim, P0), energy(&sim, P1));
    let c = give(&mut sim, P0, CardId::EnergySurge);
    auto_play(&mut sim, c, None);
    assert_eq!(energy(&sim, P0), e0 + 2);
    assert_eq!(energy(&sim, P1), e1 + 2);

    // A dead teammate gets nothing.
    let mut sim = coop("MPA4", CharacterId::Defect, CharacterId::Silent);
    sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, P1.creature(), true));
    let (e0, e1) = (energy(&sim, P0), energy(&sim, P1));
    let c = give(&mut sim, P0, CardId::EnergySurge);
    auto_play(&mut sim, c, None);
    assert_eq!(energy(&sim, P0), e0 + 2);
    assert_eq!(energy(&sim, P1), e1);
}

#[test]
fn ignition_channels_plasma_for_the_targeted_teammate() {
    let mut sim = coop("MPA5", CharacterId::Defect, CharacterId::Defect);
    let c = give(&mut sim, P0, CardId::Ignition);
    assert_eq!(play_targets(&mut sim, P0, c), vec![Some(P1.creature())]);
    let idx = sim.g.pc(P0).hand.iter().position(|&h| h == c).unwrap() as u8;
    sim.step_as(P0, Action::PlayCard { hand: idx, target: Some(P1.creature()) });
    let orbs = |sim: &Sim, p: PlayerId| sim.g.pc(p).orbs.iter().map(|o| o.id).collect::<Vec<_>>();
    assert_eq!(orbs(&sim, P1), vec![OrbId::PlasmaOrb]);
    assert!(!orbs(&sim, P0).contains(&OrbId::PlasmaOrb), "not the player who played it");
}

// ------------------------------------------------------------------ card-owner filters

#[test]
fn stomp_gets_cheaper_only_for_its_owners_attacks() {
    let mut sim = coop("MPA6", CharacterId::Ironclad, CharacterId::Ironclad);
    let stomp = give(&mut sim, P0, CardId::Stomp);
    let base = card::cost(&sim.g, stomp);
    let s1 = give(&mut sim, P1, CardId::StrikeIronclad);
    let e = enemy(&sim, 0);
    auto_play(&mut sim, s1, Some(e));
    assert_eq!(card::cost(&sim.g, stomp), base, "a teammate's attack does not count");
    let s0 = give(&mut sim, P0, CardId::StrikeIronclad);
    auto_play(&mut sim, s0, Some(e));
    assert_eq!(card::cost(&sim.g, stomp), base - 1);
}

#[test]
fn a_power_counts_only_its_owners_cards() {
    // Rage: block for every attack *its owner* plays.
    let mut sim = coop("MPA7", CharacterId::Ironclad, CharacterId::Silent);
    apply_power(&mut sim, P0.creature(), PowerId::RagePower, 3);
    let e = enemy(&sim, 0);
    let s1 = give(&mut sim, P1, CardId::StrikeSilent);
    auto_play(&mut sim, s1, Some(e));
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
    let s0 = give(&mut sim, P0, CardId::StrikeIronclad);
    auto_play(&mut sim, s0, Some(e));
    assert_eq!(sim.g.creature(P0.creature()).block, 3);
    assert_eq!(sim.g.creature(P1.creature()).block, 0);
}

#[test]
fn focus_modifies_only_its_owners_orbs() {
    let mut sim = coop("MPA8", CharacterId::Defect, CharacterId::Defect);
    apply_power(&mut sim, P0.creature(), PowerId::FocusPower, 2);
    sim.with_cx(|cx| sts2::core::prelude::OrbCmd::channel(cx, P0, OrbId::FrostOrb));
    sim.with_cx(|cx| sts2::core::prelude::OrbCmd::channel(cx, P1, OrbId::FrostOrb));
    let passive = |sim: &Sim, p: PlayerId| {
        let o = sim.g.pc(p).orbs[0].clone();
        sts2::core::orbs::passive_val(&sim.g, &o)
    };
    assert_eq!(passive(&sim, P0), Dec::from_i32(4));
    assert_eq!(passive(&sim, P1), Dec::from_i32(2));
}

// ------------------------------------------------------------------ player hooks

#[test]
fn hand_draw_powers_and_relics_count_for_their_owner_only() {
    sts2::init();
    let mut a = SandboxSpec::new("MPA9", CharacterId::Silent);
    a.relics = Some(vec![RelicId::RingOfTheSnake]);
    let mut b = SandboxSpec::new("MPA9", CharacterId::Defect);
    b.relics = Some(Vec::new());
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![DUMMY]));
    assert_eq!(sim.g.pc(P0).hand.len(), 7, "Ring of the Snake: +2 on turn 1 for its holder");
    assert_eq!(sim.g.pc(P1).hand.len(), 5);
    // Machine Learning on P1: one more card on P1's hand draws only.
    apply_power(&mut sim, P1.creature(), PowerId::MachineLearningPower, 1);
    sim.step_as(P0, Action::EndTurn);
    sim.step_as(P1, Action::EndTurn);
    assert_eq!(sim.g.pc(P0).hand.len(), 5);
    assert_eq!(sim.g.pc(P1).hand.len(), 6);
}

#[test]
fn energy_reset_powers_channel_for_their_owner() {
    let mut sim = coop("MPA10", CharacterId::Defect, CharacterId::Defect);
    apply_power(&mut sim, P0.creature(), PowerId::LightningRodPower, 1);
    sim.step_as(P0, Action::EndTurn);
    sim.step_as(P1, Action::EndTurn);
    let orbs = |sim: &Sim, p: PlayerId| sim.g.pc(p).orbs.iter().map(|o| o.id).collect::<Vec<_>>();
    assert_eq!(orbs(&sim, P0), vec![OrbId::LightningOrb]);
    assert!(orbs(&sim, P1).is_empty());
}
