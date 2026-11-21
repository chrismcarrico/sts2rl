//! Co-op multiplayer content pass for `powers-shared`, `misc` and the monster packages: power
//! scaling for enemies, owner filters of player hooks, card-owner filters, potion targets, monster
//! moves that hit every player, and monster HP scaling. Two players throughout.

use sts2::core::prelude::{combat, CardPileCmd, Dec, PowerCmd};
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn spec(seed: &str, c: CharacterId, deck: &[(CardId, u8)]) -> SandboxSpec {
    let mut s = SandboxSpec::new(seed, c);
    if !deck.is_empty() {
        s.deck = Some(deck.to_vec());
    }
    s.relics = Some(Vec::new());
    s
}

fn coop(seed: &str, decks: [&[(CardId, u8)]; 2], combat: SandboxCombat) -> Sim {
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[spec(seed, CharacterId::Ironclad, decks[0]), spec(seed, CharacterId::Defect, decks[1])]);
    sim.start_combat(combat);
    sim
}

fn dummy(seed: &str) -> Sim {
    coop(seed, [&[], &[]], SandboxCombat::Monsters(vec![MonsterId::BigDummy]))
}

fn apply(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32, applier: Option<CreatureId>) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), applier, None).map(|_| ()));
}

fn amount(sim: &Sim, c: CreatureId, id: PowerId) -> Option<i32> {
    sim.g.get_power(c, id).map(|p| sim.g.power(p).amount)
}

fn end_round(sim: &mut Sim) {
    for p in [P0, P1] {
        if sim.acting_players().contains(&p) {
            sim.step_as(p, Action::EndTurn);
        }
    }
}

fn count_in(sim: &Sim, p: PlayerId, id: CardId) -> usize {
    sim.g.combat_cards_of(p).into_iter().filter(|c| sim.g.card(*c).id == id).count()
}

// ------------------------------------------------------------------ scaling for enemies

#[test]
fn scaling_powers_scale_on_enemies_with_two_players() {
    // `ShouldScaleInMultiplayer => true` with the base `GetScaledAmountForMultiplayer`: amount * players.
    for id in [
        PowerId::RampartPower,
        PowerId::PlowPower,
        PowerId::CurlUpPower,
        PowerId::FlutterPower,
        PowerId::HardenedShellPower,
        PowerId::ShriekPower,
        PowerId::RegenPower,
    ] {
        let mut sim = dummy("MPPMM1");
        let e = sim.g.combat().enemies[0];
        apply(&mut sim, e, id, 3, Some(e));
        assert_eq!(amount(&sim, e, id), Some(6), "{id:?}: 3 x 2 players");
        // A player receiving it is not scaled.
        apply(&mut sim, P0.creature(), id, 3, None);
        assert_eq!(amount(&sim, P0.creature(), id), Some(3), "{id:?} on a player");
    }
}

#[test]
fn custom_scaling_overrides_at_two_players() {
    // (power, applied, expected on an enemy with 2 players)
    let cases = [
        (PowerId::ArtifactPower, 3, 4),   // amount + players - 1
        (PowerId::BufferPower, 2, 6),     // ((players - 1) * 2 + 1) * amount
        (PowerId::PlatingPower, 2, 6),    // ((players - 1) * 2 + 1) * amount
        (PowerId::SkittishPower, 4, 6),   // amount * (1 + (players - 1) * 0.5)
        (PowerId::SlipperyPower, 2, 4),   // amount * players
    ];
    for (id, applied, expected) in cases {
        let mut sim = dummy("MPPMM2");
        let e = sim.g.combat().enemies[0];
        apply(&mut sim, e, id, applied, Some(e));
        assert_eq!(amount(&sim, e, id), Some(expected), "{id:?}");
    }
}

#[test]
fn plating_on_an_enemy_decrements_by_the_player_count() {
    let mut sim = dummy("MPPMM3");
    let e = sim.g.combat().enemies[0];
    apply(&mut sim, e, PowerId::PlatingPower, 4, Some(e));
    assert_eq!(amount(&sim, e, PowerId::PlatingPower), Some(12));
    // Round 1's enemy turn does not decrement; round 2's takes `Decrement` = 2.
    end_round(&mut sim);
    assert_eq!(amount(&sim, e, PowerId::PlatingPower), Some(12));
    end_round(&mut sim);
    assert_eq!(amount(&sim, e, PowerId::PlatingPower), Some(10));
}

// ------------------------------------------------------------------ owner filters of player hooks

#[test]
fn next_turn_draw_and_energy_powers_only_help_their_owner() {
    let mut sim = dummy("MPPMM4");
    apply(&mut sim, P0.creature(), PowerId::DrawCardsNextTurnPower, 2, None);
    apply(&mut sim, P1.creature(), PowerId::EnergyNextTurnPower, 2, None);
    end_round(&mut sim);
    assert_eq!(sim.g.pc(P0).hand.len(), 7, "P0 draws 5 + 2");
    assert_eq!(sim.g.pc(P1).hand.len(), 5, "P1 draws 5");
    assert_eq!(sim.g.pc(P0).energy, 3);
    assert_eq!(sim.g.pc(P1).energy, 5, "P1 gains 2 energy");
}

#[test]
fn no_draw_only_stops_its_owner() {
    let mut sim = dummy("MPPMM5");
    apply(&mut sim, P1.creature(), PowerId::NoDrawPower, 1, None);
    let (h0, h1) = (sim.g.pc(P0).hand.len(), sim.g.pc(P1).hand.len());
    sim.with_cx(|cx| {
        CardPileCmd::draw(cx, P0, Dec::ONE, false)?;
        CardPileCmd::draw(cx, P1, Dec::ONE, false).map(|_| ())
    });
    assert_eq!(sim.g.pc(P0).hand.len(), h0 + 1);
    assert_eq!(sim.g.pc(P1).hand.len(), h1);
}

// ------------------------------------------------------------------ card-owner filters

#[test]
fn dexterity_only_adds_to_its_owners_cards() {
    let defends: &[(CardId, u8)] = &[(CardId::DefendDefect, 0); 5];
    let mut sim = coop("MPPMM6", [&[], defends], SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    apply(&mut sim, P0.creature(), PowerId::DexterityPower, 3, None);
    let play = sim.legal_actions_for(P1).iter().copied().find(|a| matches!(a, Action::PlayCard { .. })).expect("a Defend");
    sim.step_as(P1, play);
    assert_eq!(sim.g.creature(P1.creature()).block, 5, "P0's Dexterity does not boost P1's Defend");
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
}

#[test]
fn tangled_and_hex_afflict_only_the_owners_cards() {
    let mut sim = dummy("MPPMM7");
    apply(&mut sim, P0.creature(), PowerId::TangledPower, 1, None);
    let e = sim.g.combat().enemies[0];
    apply(&mut sim, P1.creature(), PowerId::HexPower, 1, Some(e));
    let afflicted = |sim: &Sim, p: PlayerId, a: AfflictionId| sim.g.combat_cards_of(p).into_iter().filter(|c| sim.g.card(*c).afflict.as_ref().is_some_and(|x| x.id == a)).count();
    assert!(afflicted(&sim, P0, AfflictionId::Entangled) > 0, "P0's attacks are Entangled");
    assert_eq!(afflicted(&sim, P1, AfflictionId::Entangled), 0, "P1's cards are not");
    assert!(afflicted(&sim, P1, AfflictionId::Hexed) > 0, "P1's cards are Hexed");
    assert_eq!(afflicted(&sim, P0, AfflictionId::Hexed), 0);
    // A card entering combat for P1 is not Entangled by P0's power.
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, P1, CardId::StrikeDefect);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom).map(|_| ())
    });
    assert!(sim.g.pc(P1).hand.iter().all(|c| sim.g.card(*c).afflict.as_ref().is_none_or(|x| x.id != AfflictionId::Entangled)));
}

// ------------------------------------------------------------------ potions

#[test]
fn an_any_player_potion_acts_for_its_target_not_its_owner() {
    sts2::init();
    let mut a = spec("MPPMM8", CharacterId::Ironclad, &[]);
    a.potions = vec![PotionId::EnergyPotion];
    let b = spec("MPPMM8", CharacterId::Defect, &[]);
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let throw = sim
        .legal_actions_for(P0)
        .iter()
        .copied()
        .find(|a| matches!(a, Action::UsePotion { target: Some(t), .. } if *t == P1.creature()))
        .expect("Energy Potion can target the teammate");
    sim.step_as(P0, throw);
    assert_eq!(sim.g.pc(P1).energy, 5, "the target gains the energy");
    assert_eq!(sim.g.pc(P0).energy, 3, "the thrower does not");
    assert!(sim.g.player(P0).potions.iter().all(|p| p.is_none()), "the thrower's potion is used");
}

#[test]
fn block_potion_drunk_by_its_owner_blocks_its_owner() {
    sts2::init();
    let a = spec("MPPMM9", CharacterId::Ironclad, &[]);
    let mut b = spec("MPPMM9", CharacterId::Defect, &[]);
    b.potions = vec![PotionId::BlockPotion];
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let drink = sim
        .legal_actions_for(P1)
        .iter()
        .copied()
        .find(|a| matches!(a, Action::UsePotion { target: Some(t), .. } if *t == P1.creature()))
        .expect("P1 can drink the Block Potion");
    sim.step_as(P1, drink);
    assert!(sim.g.creature(P1.creature()).block > 0);
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
}

// ------------------------------------------------------------------ monsters

#[test]
fn a_status_move_gives_every_player_their_own_cards() {
    // Noisebot always uses NOISE_MOVE: two Dazed for each target's player.
    let mut sim = coop("MPPMM10", [&[], &[]], SandboxCombat::Monsters(vec![MonsterId::Noisebot]));
    assert_eq!(count_in(&sim, P0, CardId::Dazed) + count_in(&sim, P1, CardId::Dazed), 0);
    end_round(&mut sim);
    assert_eq!(count_in(&sim, P0, CardId::Dazed), 2);
    assert_eq!(count_in(&sim, P1, CardId::Dazed), 2);
    for p in [P0, P1] {
        for c in sim.g.combat_cards_of(p) {
            assert_eq!(sim.g.card(c).owner, p);
        }
    }
}

#[test]
fn a_discard_status_move_reaches_every_player() {
    // SlimedBerserker's first move is VOMIT_ICHOR (10 Slimed into the discard pile).
    let mut sim = coop("MPPMM11", [&[], &[]], SandboxCombat::Monsters(vec![MonsterId::SlimedBerserker]));
    end_round(&mut sim);
    let (a, b) = (count_in(&sim, P0, CardId::Slimed), count_in(&sim, P1, CardId::Slimed));
    assert_eq!(a, b, "each player gets the same Slimed");
    assert!(a > 0, "the move added Slimed");
}

#[test]
fn monster_hp_is_scaled_for_two_players() {
    sts2::init();
    let solo = {
        let mut s = Sim::sandbox_coop(&[spec("MPPMM12", CharacterId::Ironclad, &[])]);
        s.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
        s.g.creature(s.g.combat().enemies[0]).max_hp
    };
    let sim = dummy("MPPMM12");
    let duo = sim.g.creature(sim.g.combat().enemies[0]).max_hp;
    assert_eq!(duo, solo * 2);
}

#[test]
fn decimillipede_segments_keep_distinct_scaled_hp() {
    let sim = coop("MPPMM13", [&[], &[]], SandboxCombat::Encounter(EncounterId::DecimillipedeElite));
    let hps: Vec<i32> = sim.g.combat().enemies.iter().map(|e| sim.g.creature(*e).max_hp).collect();
    assert!(hps.len() >= 2);
    for (i, a) in hps.iter().enumerate() {
        assert_eq!(a % 2, 0, "segment HP is even");
        for b in &hps[i + 1..] {
            assert_ne!(a, b, "segments have distinct max HP");
        }
    }
    for e in &sim.g.combat().enemies {
        let def = sim.g.creature(*e).monster_id().expect("monster").def();
        assert!(sim.g.creature(*e).max_hp > def.max_hp.base, "{hps:?} scaled above the one-player range");
    }
}
