use sts2::*;

fn ironclad(seed: &str) -> Sim {
    sts2::init();
    Sim::sandbox(&SandboxSpec::new(seed, CharacterId::Ironclad))
}

fn hand_index(sim: &Sim, id: CardId) -> u8 {
    let c = sim.g.combat();
    c.pcs[0].hand.iter().position(|u| sim.g.card(*u).id == id).unwrap_or_else(|| panic!("{id:?} not in hand")) as u8
}

#[test]
fn opening_state() {
    let mut sim = ironclad("TEST1");
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    assert_eq!(sim.context(), Context::CombatPlay);
    let c = sim.g.combat();
    assert_eq!(c.pcs[0].hand.len(), 5);
    assert_eq!(c.pcs[0].draw.len(), 5);
    assert_eq!(c.pcs[0].energy, 3);
    assert_eq!(c.enemies.len(), 1);
    let e = sim.g.creature(c.enemies[0]);
    assert!((42..=46).contains(&e.hp), "nibbit hp {}", e.hp);
    assert_eq!(sim.g.creature(CreatureId::PLAYER).hp, 80);
    // A lone Nibbit opens with Butt.
    assert!(sts2::core::monster::intends_to_attack(&sim.g, c.enemies[0]));
}

#[test]
fn bash_strike_defend_and_enemy_turn() {
    // Find a seed whose opening hand has Bash, a Strike and a Defend.
    let mut sim = (0..200)
        .map(|i| {
            let mut s = ironclad(&format!("SEED{i}"));
            s.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
            s
        })
        .find(|s| {
            let c = s.g.combat();
            let ids: Vec<CardId> = c.pcs[0].hand.iter().map(|u| s.g.card(*u).id).collect();
            ids.contains(&CardId::Bash) && ids.contains(&CardId::StrikeIronclad) && ids.contains(&CardId::DefendIronclad)
        })
        .expect("a suitable seed");
    let enemy = sim.g.combat().enemies[0];
    let hp0 = sim.g.creature(enemy).hp;

    let i = hand_index(&sim, CardId::Bash);
    sim.step(Action::PlayCard { hand: i, target: Some(enemy) });
    assert_eq!(sim.g.creature(enemy).hp, hp0 - 8);
    assert_eq!(sim.g.power_amount(enemy, PowerId::VulnerablePower), 2);
    assert_eq!(sim.g.combat().pcs[0].energy, 1);

    let i = hand_index(&sim, CardId::StrikeIronclad);
    sim.step(Action::PlayCard { hand: i, target: Some(enemy) });
    assert_eq!(sim.g.creature(enemy).hp, hp0 - 8 - 9, "6 damage * 1.5 vulnerable");
    assert_eq!(sim.g.combat().pcs[0].energy, 0);
    // No energy left: only EndTurn is legal.
    assert_eq!(sim.legal_actions(), &[Action::EndTurn]);

    sim.step(Action::EndTurn);
    // Nibbit (alone) butts for 12; the player had no block.
    assert_eq!(sim.g.creature(CreatureId::PLAYER).hp, 80 - 12);
    // Vulnerable ticks down at the end of the enemy turn.
    assert_eq!(sim.g.power_amount(enemy, PowerId::VulnerablePower), 1);
    let c = sim.g.combat();
    assert_eq!(c.round, 2);
    assert_eq!(c.turn_number, 2);
    assert_eq!(c.pcs[0].hand.len(), 5);
    assert_eq!(c.pcs[0].energy, 3);
    assert_eq!(c.pcs[0].discard.len(), 5);
    assert_eq!(c.pcs[0].draw.len(), 0);
}

#[test]
fn defend_blocks_and_block_expires() {
    let mut sim = (0..200)
        .map(|i| {
            let mut s = ironclad(&format!("BLK{i}"));
            s.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
            s
        })
        .find(|s| s.g.combat().pcs[0].hand.iter().filter(|u| s.g.card(**u).id == CardId::DefendIronclad).count() >= 2)
        .expect("a suitable seed");
    for _ in 0..2 {
        let i = hand_index(&sim, CardId::DefendIronclad);
        sim.step(Action::PlayCard { hand: i, target: None });
    }
    assert_eq!(sim.g.creature(CreatureId::PLAYER).block, 10);
    sim.step(Action::EndTurn);
    assert_eq!(sim.g.creature(CreatureId::PLAYER).hp, 80 - 2, "12 damage into 10 block");
    assert_eq!(sim.g.creature(CreatureId::PLAYER).block, 0, "block cleared at the start of the player's turn");
}

fn playout(seed: &str, enc: EncounterId) -> (Sim, usize) {
    let mut sim = ironclad(seed);
    sim.start_combat(SandboxCombat::Encounter(enc));
    let mut rng = sts2::core::dotnet::Rng::new(12345);
    let mut steps = 0;
    while sim.in_combat() {
        let acts = sim.legal_actions().to_vec();
        assert!(!acts.is_empty());
        let a = acts[rng.next_int(acts.len() as i32) as usize];
        sim.step(a);
        steps += 1;
        assert!(steps < 5000, "combat did not terminate");
    }
    (sim, steps)
}

#[test]
fn random_playouts_terminate_and_are_deterministic() {
    for enc in [EncounterId::NibbitsWeak, EncounterId::NibbitsNormal] {
        for i in 0..50 {
            let seed = format!("PLAY{i}");
            let (a, steps_a) = playout(&seed, enc);
            let (b, steps_b) = playout(&seed, enc);
            assert_eq!(steps_a, steps_b);
            assert_eq!(a.state_hash(), b.state_hash());
            match a.context() {
                Context::CombatOver { victory: true } => {
                    assert!(a.g.creature(CreatureId::PLAYER).hp > 0);
                }
                Context::GameOver | Context::CombatOver { victory: false } => {
                    assert_eq!(a.g.creature(CreatureId::PLAYER).hp, 0);
                }
                c => panic!("unexpected context {c:?}"),
            }
        }
    }
}

#[test]
fn burning_blood_heals_after_victory() {
    // Play Strikes/Bash only until the Nibbit dies; with 80 HP the Ironclad always wins.
    let mut sim = ironclad("HEAL");
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let mut hp_before_kill = 0;
    while sim.in_combat() {
        hp_before_kill = sim.g.creature(CreatureId::PLAYER).hp;
        let acts = sim.legal_actions().to_vec();
        let a = acts.iter().copied().find(|a| matches!(a, Action::PlayCard { target: Some(_), .. })).unwrap_or(Action::EndTurn);
        sim.step(a);
    }
    assert_eq!(sim.context(), Context::CombatOver { victory: true });
    let hp = sim.g.creature(CreatureId::PLAYER).hp;
    assert_eq!(hp, (hp_before_kill + 6).min(80));
}
