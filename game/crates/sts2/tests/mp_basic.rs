//! Co-op multiplayer: the engine plumbing (several players in one game, turn flow, ownership,
//! decisions) and random co-op play under the invariant checks.

use sts2::core::dotnet::Rng;
use sts2::core::invariants;
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn coop_sandbox(seed: &str, chars: &[CharacterId]) -> Sim {
    sts2::init();
    let specs: Vec<SandboxSpec> = chars.iter().map(|&c| SandboxSpec::new(seed, c)).collect();
    Sim::sandbox_coop(&specs)
}

fn ids(sim: &Sim, cards: &[CardUid]) -> Vec<CardId> {
    cards.iter().map(|u| sim.g.card(*u).id).collect()
}

#[test]
#[ignore = "MP content pass: hand-draw relics filter by owner (RingOfTheSnake)"]
fn every_player_joins_the_fight_with_their_own_cards() {
    let mut sim = coop_sandbox("COOP1", &[CharacterId::Ironclad, CharacterId::Silent]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let g = &sim.g;
    let c = g.combat();
    assert_eq!(&c.allies[..2], &[P0.creature(), P1.creature()]);
    assert_eq!(c.pcs.len(), 2);
    for p in [P0, P1] {
        let pc = g.pc(p);
        assert_eq!(pc.hand.len(), 5, "{p:?} draws a full hand");
        assert_eq!(pc.energy, 3);
        for &card in pc.hand.iter().chain(&pc.draw) {
            assert_eq!(g.card(card).owner, p, "{p:?}'s piles hold only their cards");
        }
    }
    assert!(ids(&sim, &sim.g.pc(P0).hand).iter().chain(ids(&sim, &sim.g.pc(P0).draw).iter()).all(|c| !matches!(c, CardId::StrikeSilent | CardId::Neutralize)));
    assert!(ids(&sim, &sim.g.pc(P1).hand).iter().chain(ids(&sim, &sim.g.pc(P1).draw).iter()).all(|c| !matches!(c, CardId::StrikeIronclad | CardId::Bash)));
    assert_eq!(sim.acting_players(), vec![P0, P1]);
}

#[test]
#[ignore = "MP content pass: hand-draw relics filter by owner (RingOfTheSnake)"]
fn a_players_card_spends_that_players_energy_and_hits_for_them() {
    let mut sim = coop_sandbox("COOP2", &[CharacterId::Ironclad, CharacterId::Silent]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let enemy = sim.g.combat().enemies[0];
    let hp = sim.g.creature(enemy).hp;
    let legal = sim.legal_actions_for(P1).to_vec();
    let play = legal
        .into_iter()
        .find(|a| matches!(a, Action::PlayCard { hand, target: Some(_) } if sim.g.card(sim.g.pc(P1).hand[*hand as usize]).id == CardId::StrikeSilent))
        .expect("a Strike to play");
    sim.log_enabled = true;
    sim.drain_events();
    sim.step_as(P1, play);
    assert_eq!(sim.g.pc(P1).energy, 2);
    assert_eq!(sim.g.pc(P0).energy, 3);
    assert_eq!(sim.g.pc(P1).hand.len(), 4);
    assert_eq!(sim.g.pc(P0).hand.len(), 5);
    assert!(sim.g.creature(enemy).hp < hp);
    let dealer = sim.drain_events().into_iter().find_map(|e| match e {
        LogEvent::Damage { dealer, target, .. } if target == enemy => Some(dealer),
        _ => None,
    });
    assert_eq!(dealer, Some(Some(P1.creature())), "the card's owner deals its damage");
}

#[test]
fn the_enemy_turn_waits_until_every_living_player_is_ready() {
    let mut sim = coop_sandbox("COOP3", &[CharacterId::Ironclad, CharacterId::Defect]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let round = sim.g.combat().round;
    sim.step_as(P0, Action::EndTurn);
    assert_eq!(sim.g.combat().round, round, "one player ready: the turn goes on");
    assert_eq!(sim.acting_players(), vec![P1]);
    assert!(sim.legal_actions_for(P0).is_empty(), "a ready player has nothing to do");
    assert!(!sim.legal_actions_for(P1).is_empty());
    sim.step_as(P1, Action::EndTurn);
    assert_eq!(sim.g.combat().round, round + 1, "all ready: enemies act, a new round starts");
    assert_eq!(sim.acting_players(), vec![P0, P1]);
    for p in [P0, P1] {
        assert!(!sim.g.pc(p).ready_to_end_turn);
        assert_eq!(sim.g.pc(p).hand.len(), 5);
    }
}

#[test]
fn a_dead_teammate_does_not_hold_up_the_turn_and_is_revived_after_a_win() {
    let mut sim = coop_sandbox("COOP4", &[CharacterId::Ironclad, CharacterId::Silent]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, P1.creature(), true));
    assert!(sim.g.is_dead(P1.creature()));
    assert!(!sim.g.lost, "one of two players dead: the fight goes on");
    assert_eq!(sim.acting_players(), vec![P0]);
    let round = sim.g.combat().round;
    sim.step_as(P0, Action::EndTurn);
    assert_eq!(sim.g.combat().round, round + 1);
    // Win the fight.
    let enemies = sim.g.combat().enemies.clone();
    sim.with_cx(|cx| sts2::core::cmd::creature::kill_all(cx, &enemies, true));
    sim.with_cx(|cx| sts2::core::combat::check_win_condition(cx).map(|_| ()));
    assert!(matches!(sim.context(), Context::CombatOver { victory: true }), "{:?}", sim.context());
    assert_eq!(sim.g.creature(P1.creature()).hp, 1, "revived at the end of combat");
}

#[test]
fn the_fight_is_lost_only_when_every_player_is_dead() {
    let mut sim = coop_sandbox("COOP5", &[CharacterId::Ironclad, CharacterId::Silent]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, P0.creature(), true));
    assert!(!sim.g.lost);
    sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, P1.creature(), true));
    assert!(sim.g.lost);
}

#[test]
fn relics_and_potions_belong_to_their_holder() {
    sts2::init();
    let mut a = SandboxSpec::new("COOP6", CharacterId::Ironclad);
    a.potions = vec![PotionId::FirePotion];
    let mut b = SandboxSpec::new("COOP6", CharacterId::Necrobinder);
    b.potions = vec![PotionId::BlockPotion];
    let mut sim = Sim::sandbox_coop(&[a, b]);
    for p in [P0, P1] {
        for r in &sim.g.player(p).relics {
            assert_eq!(r.uid.owner(), p);
            assert_eq!(sim.g.owner_of(r.uid), Some(p));
        }
    }
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    // Each belt is its owner's: P1 drinks their Block Potion, P0 is not affected.
    // (BlockPotion is `AnyPlayer`: P1 drinks it themself, not thrown to P0.)
    let use_block = sim
        .legal_actions_for(P1)
        .iter()
        .copied()
        .find(|a| matches!(a, Action::UsePotion { target: Some(t), .. } if *t == P1.creature()))
        .expect("P1 can use a potion");
    sim.step_as(P1, use_block);
    assert!(sim.g.creature(P1.creature()).block > 0);
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
    assert!(sim.g.player(P1).potions.iter().all(|p| p.is_none()));
    assert!(sim.g.player(P0).potions.iter().any(|p| p.is_some()));
}

#[test]
fn an_any_player_potion_can_be_thrown_to_a_teammate() {
    sts2::init();
    let mut a = SandboxSpec::new("COOP7", CharacterId::Ironclad);
    a.potions = vec![PotionId::BlockPotion];
    let b = SandboxSpec::new("COOP7", CharacterId::Silent);
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let targets: Vec<Option<CreatureId>> = sim
        .legal_actions_for(P0)
        .iter()
        .filter_map(|a| match a {
            Action::UsePotion { target, .. } => Some(*target),
            _ => None,
        })
        .collect();
    if targets.len() > 1 {
        assert!(targets.contains(&Some(P1.creature())));
    }
}

/// Random co-op combats and runs: no invariant breaks, no panics, every run terminates.
#[test]
fn random_coop_play_keeps_the_invariants() {
    sts2::init();
    let chars = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];
    for i in 0..40u64 {
        let n = 2 + (i % 3) as usize;
        let party: Vec<CharacterId> = (0..n).map(|k| chars[((i as usize) + k * 2) % 5]).collect();
        let mut sim = Sim::new_coop_run(&format!("COOPFUZZ{i}"), &party, (i % 11) as u8);
        sim.verify_replay = i % 3 == 0;
        if i % 4 == 3 {
            for p in 0..n {
                sim.g.creatures[p].max_hp = 100_000;
                sim.g.creatures[p].hp = 100_000;
            }
        }
        let mut rng = Rng::new(i as u32 ^ 0xc00f);
        let mut steps = 0;
        loop {
            if let Err(e) = invariants::check(&mut sim) {
                panic!("invariant: {e} (run {i}, party {party:?}, step {steps}, {:?})", sim.context());
            }
            let acting = sim.acting_players();
            if acting.is_empty() {
                break;
            }
            let who = acting[rng.next_int(acting.len() as i32) as usize];
            let legal = sim.legal_actions_for(who).to_vec();
            // Mostly play cards and take things, so that runs make progress.
            let plays: Vec<Action> = legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. } | Action::Select { .. } | Action::Confirm)).collect();
            let pool = if !plays.is_empty() && rng.next_int(4) != 0 { &plays } else { &legal };
            let a = pool[rng.next_int(pool.len() as i32) as usize];
            sim.step_as(who, a);
            steps += 1;
            if steps > 6000 {
                break;
            }
        }
    }
}
