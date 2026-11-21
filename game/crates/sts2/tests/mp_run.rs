//! Co-op runs: every player gets their own room screens (Neow, rewards, shop, rest site, treasure,
//! events), the party travels by vote.

use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn coop_run(seed: &str) -> Sim {
    sts2::init();
    Sim::new_coop_run(seed, &[CharacterId::Ironclad, CharacterId::Silent], 0)
}

/// Answers the pending choice: confirms once something is picked, else picks the first option
/// (or confirms / skips).
fn answer(sim: &mut Sim) {
    let who = sim.default_actor();
    let picked = sim.pending_choice().is_some_and(|(_, partial)| !partial.is_empty());
    let legal = sim.legal_actions_for(who).to_vec();
    let confirm = legal.iter().copied().find(|a| matches!(a, Action::Confirm));
    let a = (if picked { confirm } else { None })
        .or_else(|| legal.iter().copied().find(|a| matches!(a, Action::Select { .. })))
        .or_else(|| legal.iter().copied().find(|a| matches!(a, Action::Confirm | Action::Skip)))
        .expect("an answer");
    sim.step_as(who, a);
}

/// One step of a simple policy: in combat play a card (else end the turn), answer choices.
fn act(sim: &mut Sim) {
    if sim.pending_choice().is_some() {
        return answer(sim);
    }
    let who = sim.default_actor();
    let legal = sim.legal_actions_for(who).to_vec();
    let a = legal.iter().copied().find(|a| matches!(a, Action::PlayCard { .. })).unwrap_or(Action::EndTurn);
    sim.step_as(who, a);
}

/// Plays out choices until the run is on the map.
fn to_map(sim: &mut Sim) -> Vec<PlayerId> {
    let mut choosers = Vec::new();
    while matches!(sim.context(), Context::Choice(_)) {
        let (req, _) = sim.pending_choice().expect("choice");
        if choosers.last() != Some(&req.player) {
            choosers.push(req.player);
        }
        answer(sim);
    }
    assert_eq!(sim.context(), Context::Map);
    choosers
}

#[test]
#[ignore = "MP content pass: Neow asks its event owner (events package)"]
fn each_player_meets_neow() {
    let mut sim = coop_run("COOPRUN1");
    assert!(matches!(sim.context(), Context::Choice(SelectKind::Event)));
    let choosers = to_map(&mut sim);
    assert_eq!(choosers.first(), Some(&P0));
    assert!(choosers.contains(&P1), "player 1 also gets Neow's options: {choosers:?}");
    let p0_first_p1_after = choosers.iter().position(|p| *p == P1) > choosers.iter().position(|p| *p == P0);
    assert!(p0_first_p1_after);
}

#[test]
fn the_party_travels_once_everyone_has_voted() {
    let mut sim = coop_run("COOPRUN2");
    to_map(&mut sim);
    assert_eq!(sim.acting_players(), vec![P0, P1]);
    let travel = *sim.legal_actions_for(P0).iter().find(|a| matches!(a, Action::Travel { .. })).expect("a point to travel to");
    sim.step_as(P0, travel);
    assert_eq!(sim.context(), Context::Map, "one vote: still on the map");
    assert_eq!(sim.acting_players(), vec![P1]);
    assert!(sim.legal_actions_for(P0).is_empty());
    sim.step_as(P1, travel);
    assert_ne!(sim.context(), Context::Map, "all votes in: the party moves");
    assert!(sim.g.run().map_votes.is_empty());
}

#[test]
fn split_votes_go_to_the_lowest_slot() {
    let mut sim = coop_run("COOPRUN3");
    to_map(&mut sim);
    // The first row has a single start point; vote on the next one, where there is a choice.
    let travel = *sim.legal_actions_for(P0).iter().find(|a| matches!(a, Action::Travel { .. })).expect("travel");
    sim.step_as(P0, travel);
    sim.step_as(P1, travel);
    // Fight through to the map again.
    for p in 0..2 {
        sim.g.creatures[p].hp = 1000;
        sim.g.creatures[p].max_hp = 1000;
    }
    let mut guard = 0;
    while sim.context() != Context::Map {
        act(&mut sim);
        guard += 1;
        assert!(guard < 5000, "stuck in {:?}", sim.context());
        if matches!(sim.context(), Context::RunOver { .. }) {
            return;
        }
    }
    let options: Vec<Action> = sim.legal_actions_for(P0).iter().copied().filter(|a| matches!(a, Action::Travel { .. })).collect();
    if options.len() < 2 {
        return;
    }
    sim.step_as(P0, options[0]);
    sim.step_as(P1, options[1]);
    let Action::Travel { col, row } = options[0] else { unreachable!() };
    let now = sim.g.run().visited.last().copied().expect("visited");
    assert_eq!((now.col, now.row), (col as i32, row as i32), "a 1-1 split goes to player 0's pick");
}

#[test]
fn each_player_gets_their_own_rewards_after_a_fight() {
    let mut sim = coop_run("COOPRUN4");
    to_map(&mut sim);
    let travel = *sim.legal_actions_for(P0).iter().find(|a| matches!(a, Action::Travel { .. })).expect("travel");
    sim.step_as(P0, travel);
    sim.step_as(P1, travel);
    for p in 0..2 {
        sim.g.creatures[p].hp = 1000;
        sim.g.creatures[p].max_hp = 1000;
    }
    // Fight; once the rewards screens come, skip them and note whose they are.
    let mut screens = Vec::new();
    let mut guard = 0;
    while sim.context() != Context::Map {
        if let Some((req, _)) = sim.pending_choice() {
            if req.kind == SelectKind::Rewards {
                if screens.last() != Some(&req.player) {
                    screens.push(req.player);
                }
                let who = req.player;
                let skip = sim.legal_actions_for(who).iter().copied().find(|a| matches!(a, Action::Skip)).expect("rewards can be skipped");
                sim.step_as(who, skip);
                continue;
            }
        }
        act(&mut sim);
        guard += 1;
        assert!(guard < 5000, "stuck in {:?}", sim.context());
    }
    assert_eq!(screens, vec![P0, P1]);
}
