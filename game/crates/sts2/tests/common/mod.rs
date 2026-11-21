//! Shared helpers for integration tests.
#![allow(dead_code)]

use sts2::*;

/// A sandbox game with an explicit deck (card, upgrade level) and relics.
pub fn game(seed: &str, character: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, character);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(relics.to_vec());
    Sim::sandbox(&spec)
}

/// Starts a fight against the given monsters.
pub fn fight(sim: &mut Sim, monsters: &[MonsterId]) {
    sim.start_combat(SandboxCombat::Monsters(monsters.to_vec()));
}

pub fn hand_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.combat().pcs[0].hand.iter().map(|u| sim.g.card(*u).id).collect()
}

pub fn pile_ids(sim: &Sim, pile: PileType) -> Vec<CardId> {
    sim.g.combat().pcs[0].pile(pile).iter().map(|u| sim.g.card(*u).id).collect()
}

pub fn hand_index(sim: &Sim, id: CardId) -> u8 {
    hand_ids(sim).iter().position(|c| *c == id).unwrap_or_else(|| panic!("{id:?} not in hand: {:?}", hand_ids(sim))) as u8
}

/// Plays the first copy of `id` in hand at `target`.
pub fn play(sim: &mut Sim, id: CardId, target: Option<CreatureId>) {
    let hand = hand_index(sim, id);
    sim.step(Action::PlayCard { hand, target });
}

pub fn enemy(sim: &Sim, i: usize) -> CreatureId {
    sim.g.combat().enemies[i]
}

pub fn hp(sim: &Sim, c: CreatureId) -> i32 {
    sim.g.creature(c).hp
}

pub fn block(sim: &Sim, c: CreatureId) -> i32 {
    sim.g.creature(c).block
}

pub fn player_hp(sim: &Sim) -> i32 {
    hp(sim, CreatureId::PLAYER)
}

/// Picks the pending-choice option that is card `id`.
pub fn pick_card(sim: &mut Sim, id: CardId) {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    let idx = req.cards.iter().position(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} is not an option")) as u16;
    sim.step(Action::Select { idx });
}

/// Plays random legal actions until the combat ends; returns the number of steps.
pub fn random_playout(sim: &mut Sim, rng_seed: u32, max_steps: usize) -> usize {
    let mut rng = sts2::core::dotnet::Rng::new(rng_seed);
    let mut steps = 0;
    while sim.in_combat() || sim.pending.is_some() {
        let acts = sim.legal_actions().to_vec();
        assert!(!acts.is_empty(), "no legal actions in {:?}", sim.context());
        let a = acts[rng.next_int(acts.len() as i32) as usize];
        sim.step(a);
        steps += 1;
        assert!(steps < max_steps, "combat did not terminate");
    }
    steps
}

/// Applies `amount` of a power to `target` through the normal command (hooks included).
pub fn apply_power(sim: &mut Sim, target: CreatureId, power: PowerId, amount: i32) {
    use sts2::core::prelude::*;
    sim.with_cx(|cx| PowerCmd::apply(cx, power, target, Dec::from_i32(amount), None, None).map(|_| ()));
}

pub fn power(sim: &Sim, c: CreatureId, id: PowerId) -> i32 {
    sim.g.power_amount(c, id)
}

/// A sandbox game at a given ascension.
pub fn game_asc(seed: &str, character: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId], ascension: u8) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, character);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(relics.to_vec());
    spec.ascension = ascension;
    Sim::sandbox(&spec)
}

/// Ends the turn `n` times.
pub fn end_turns(sim: &mut Sim, n: usize) {
    for _ in 0..n {
        sim.step(Action::EndTurn);
    }
}

/// The id of the move a monster intends to perform next.
pub fn next_move(sim: &Sim, c: CreatureId) -> &'static str {
    let m = sim.g.monster(c);
    let graph = sts2::core::monster::graph_of(&sim.g, c);
    graph.id(m.next_move.expect("a rolled move"))
}
