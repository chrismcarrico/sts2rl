//! Mid-effect player choices: suspension, replay, and ordering.
mod common;
use common::*;
use sts2::*;

const DUMMY: MonsterId = MonsterId::BigDummy;

#[test]
fn headbutt_puts_chosen_discard_on_top_of_draw() {
    // 5-card deck: everything is drawn on turn 1.
    let deck = [(CardId::Headbutt, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("HB", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    let e = enemy(&sim, 0);
    play(&mut sim, CardId::StrikeIronclad, Some(e));
    play(&mut sim, CardId::DefendIronclad, None);
    assert_eq!(pile_ids(&sim, PileType::Discard), vec![CardId::StrikeIronclad, CardId::DefendIronclad]);
    let hp0 = hp(&sim, e);
    play(&mut sim, CardId::Headbutt, Some(e));
    // The attack has already resolved when the choice appears.
    assert_eq!(sim.context(), Context::Choice(SelectKind::CombatPile));
    assert_eq!(hp(&sim, e), hp0 - 9);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 2);
    assert_eq!((req.min, req.max), (1, 1));
    pick_card(&mut sim, CardId::DefendIronclad);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(hp(&sim, e), hp0 - 9, "replay must not double-apply the attack");
    assert_eq!(pile_ids(&sim, PileType::Draw), vec![CardId::DefendIronclad]);
    assert_eq!(pile_ids(&sim, PileType::Discard), vec![CardId::StrikeIronclad, CardId::Headbutt]);
    assert_eq!(sim.g.combat().pcs[0].energy, 0);
}

#[test]
fn headbutt_with_single_discard_auto_resolves() {
    let deck = [(CardId::Headbutt, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("HB1", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    let e = enemy(&sim, 0);
    play(&mut sim, CardId::StrikeIronclad, Some(e));
    play(&mut sim, CardId::Headbutt, Some(e));
    assert_eq!(sim.context(), Context::CombatPlay, "one candidate: no decision");
    assert_eq!(pile_ids(&sim, PileType::Draw), vec![CardId::StrikeIronclad]);
}

#[test]
fn true_grit_base_is_random_upgraded_is_a_choice() {
    let deck = [(CardId::TrueGrit, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("TG", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    play(&mut sim, CardId::TrueGrit, None);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(block(&sim, CreatureId::PLAYER), 7);
    assert_eq!(sim.g.combat().pcs[0].exhaust.len(), 1);
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 3);

    let deck = [(CardId::TrueGrit, 1), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("TG", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    play(&mut sim, CardId::TrueGrit, None);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Hand));
    assert_eq!(block(&sim, CreatureId::PLAYER), 9);
    pick_card(&mut sim, CardId::Bash);
    assert_eq!(pile_ids(&sim, PileType::Exhaust), vec![CardId::Bash]);
    assert_eq!(block(&sim, CreatureId::PLAYER), 9);
}

#[test]
fn burning_pact_exhausts_then_draws() {
    let deck = [
        (CardId::BurningPact, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0),
        (CardId::Anger, 0), (CardId::Anger, 0), (CardId::Anger, 0),
    ];
    // Find a seed that draws Burning Pact on turn 1.
    let mut sim = (0..100)
        .map(|i| {
            let mut s = game(&format!("BP{i}"), CharacterId::Ironclad, &deck, &[]);
            fight(&mut s, &[DUMMY]);
            s
        })
        .find(|s| hand_ids(s).contains(&CardId::BurningPact))
        .unwrap();
    let before = hand_ids(&sim);
    play(&mut sim, CardId::BurningPact, None);
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 4);
    let victim = sim.g.card(req.cards[0]).id;
    sim.step(Action::Select { idx: 0 });
    assert_eq!(pile_ids(&sim, PileType::Exhaust), vec![victim]);
    assert_eq!(sim.g.combat().pcs[0].hand.len(), before.len() - 2 + 2);
}

#[test]
fn armaments_upgrade_choice_and_upgraded_upgrades_all() {
    let deck = [(CardId::Armaments, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("ARM", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    play(&mut sim, CardId::Armaments, None);
    assert_eq!(sim.context(), Context::Choice(SelectKind::HandForUpgrade));
    pick_card(&mut sim, CardId::Bash);
    let bash = sim.g.combat().pcs[0].hand.iter().copied().find(|c| sim.g.card(*c).id == CardId::Bash).unwrap();
    assert!(sim.g.card(bash).is_upgraded());
    assert_eq!(sim.g.card(bash).var_int(Var::Damage), 10);
    assert_eq!(sim.g.card(bash).var_int(Var::VulnerablePower), 3);
    // The deck copy is untouched: upgrades in combat are temporary.
    let deck_bash = sim.g.players[0].deck.iter().copied().find(|c| sim.g.card(*c).id == CardId::Bash).unwrap();
    assert!(!sim.g.card(deck_bash).is_upgraded());

    let deck = [(CardId::Armaments, 1), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("ARM", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    play(&mut sim, CardId::Armaments, None);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert!(sim.g.combat().pcs[0].hand.iter().all(|c| sim.g.card(*c).is_upgraded()));
}

#[test]
fn gambling_chip_choice_at_turn_start() {
    let deck: Vec<(CardId, u8)> = [CardId::StrikeIronclad; 5].iter().map(|c| (*c, 0)).chain([CardId::DefendIronclad; 5].iter().map(|c| (*c, 0))).collect();
    let mut sim = game("CHIP", CharacterId::Ironclad, &deck, &[RelicId::GamblingChip]);
    fight(&mut sim, &[DUMMY]);
    // Combat opens directly into the Gambling Chip selection.
    assert_eq!(sim.context(), Context::Choice(SelectKind::HandForDiscard));
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 5);
    assert_eq!((req.min, req.max), (0, 5));
    let h0 = sim.state_hash();
    // Any number may be picked; Confirm is available from zero.
    assert!(sim.legal_actions().contains(&Action::Confirm));
    sim.step(Action::Select { idx: 0 });
    sim.step(Action::Select { idx: 3 });
    assert_ne!(sim.state_hash(), h0);
    sim.step(Action::Confirm);
    assert_eq!(sim.context(), Context::CombatPlay);
    let c = sim.g.combat();
    assert_eq!(c.pcs[0].hand.len(), 5);
    assert_eq!(c.pcs[0].discard.len(), 2);
    assert_eq!(c.pcs[0].draw.len(), 3);
    assert_eq!(c.pcs[0].energy, 3);

    // Declining discards nothing.
    let mut sim = game("CHIP", CharacterId::Ironclad, &deck, &[RelicId::GamblingChip]);
    fight(&mut sim, &[DUMMY]);
    sim.step(Action::Confirm);
    assert_eq!(sim.g.combat().pcs[0].discard.len(), 0);
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 5);
    // No second prompt on turn 2.
    sim.step(Action::EndTurn);
    assert_eq!(sim.context(), Context::CombatPlay);
}

#[test]
fn whirlwind_spends_all_energy_and_hits_x_times() {
    let deck = [(CardId::Whirlwind, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("WW", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[MonsterId::BigDummy, MonsterId::BigDummy]);
    let (a, b) = (enemy(&sim, 0), enemy(&sim, 1));
    let (ha, hb) = (hp(&sim, a), hp(&sim, b));
    play(&mut sim, CardId::DefendIronclad, None);
    play(&mut sim, CardId::Whirlwind, None);
    assert_eq!(sim.g.combat().pcs[0].energy, 0);
    assert_eq!(hp(&sim, a), ha - 10);
    assert_eq!(hp(&sim, b), hb - 10);
}

#[test]
fn anger_adds_a_copy_to_discard() {
    let deck = [(CardId::Anger, 0), (CardId::StrikeIronclad, 0), (CardId::DefendIronclad, 0), (CardId::Bash, 0), (CardId::Inflame, 0)];
    let mut sim = game("ANG", CharacterId::Ironclad, &deck, &[]);
    fight(&mut sim, &[DUMMY]);
    let e = enemy(&sim, 0);
    play(&mut sim, CardId::Anger, Some(e));
    assert_eq!(pile_ids(&sim, PileType::Discard), vec![CardId::Anger, CardId::Anger]);
    assert_eq!(sim.g.combat().pcs[0].energy, 3);
}

#[test]
fn havoc_plays_and_exhausts_top_of_draw() {
    // 6 cards: one stays in the draw pile.
    let deck = [
        (CardId::Havoc, 0), (CardId::Havoc, 0), (CardId::Havoc, 0), (CardId::Havoc, 0), (CardId::Havoc, 0), (CardId::Inflame, 0),
    ];
    let mut sim = (0..200)
        .map(|i| {
            let mut s = game(&format!("HV{i}"), CharacterId::Ironclad, &deck, &[]);
            fight(&mut s, &[DUMMY]);
            s
        })
        .find(|s| pile_ids(s, PileType::Draw) == vec![CardId::Inflame])
        .unwrap();
    play(&mut sim, CardId::Havoc, None);
    assert_eq!(sim.g.power_amount(CreatureId::PLAYER, PowerId::StrengthPower), 2);
    // Powers leave play; nothing is exhausted, and Inflame is gone from every pile.
    assert!(pile_ids(&sim, PileType::Draw).is_empty());
    assert!(!pile_ids(&sim, PileType::Exhaust).contains(&CardId::Inflame));
}

#[test]
fn battle_trance_blocks_further_draws_this_turn() {
    let deck: Vec<(CardId, u8)> =
        [(CardId::BattleTrance, 0), (CardId::PommelStrike, 0)].into_iter().chain((0..10).map(|_| (CardId::StrikeIronclad, 0))).collect();
    let mut sim = (0..300)
        .map(|i| {
            let mut s = game(&format!("BT{i}"), CharacterId::Ironclad, &deck, &[]);
            fight(&mut s, &[DUMMY]);
            s
        })
        .find(|s| hand_ids(s).contains(&CardId::BattleTrance) && hand_ids(s).contains(&CardId::PommelStrike))
        .unwrap();
    let e = enemy(&sim, 0);
    play(&mut sim, CardId::BattleTrance, None);
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 7);
    assert!(sim.g.has_power(CreatureId::PLAYER, PowerId::NoDrawPower));
    play(&mut sim, CardId::PommelStrike, Some(e));
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 6, "Pommel Strike's draw is prevented");
    sim.step(Action::EndTurn);
    assert!(!sim.g.has_power(CreatureId::PLAYER, PowerId::NoDrawPower));
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 5);
}
