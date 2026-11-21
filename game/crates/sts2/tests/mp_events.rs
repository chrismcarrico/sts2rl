//! Co-op multiplayer: events run for their owner (`EventModel.Owner`), `Players.Count` branches and
//! `Players.All` gates of the events packages (`events-a`, `events-b`, `events-ancient`).
//!
//! The engine visits events for the first player only (`run::event::visit(cx, P0, ..)`), so these
//! tests run `event::visit` for a chosen player in a root of their own, answering its choices.

use sts2::core::exec::{fingerprint, Answer, Cx, Exec, Interrupt};
use sts2::core::registry::event_b;
use sts2::core::run::{self, event, types::Phase};
use sts2::core::dotnet::Dec;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn coop_run(seed: &str) -> Sim {
    sts2::init();
    Sim::new_coop_run(seed, &[CharacterId::Ironclad, CharacterId::Silent], 0)
}

fn solo_run(seed: &str) -> Sim {
    sts2::init();
    Sim::new_run(seed, CharacterId::Ironclad, 0)
}

/// Enters `id` as an event room for `who` and answers its choices with `pick` (given the request
/// and how many have been answered) until the event returns. Every choice must be `who`'s.
/// Returns the game after the event and the requests that were asked.
fn run_event_for(sim: &Sim, who: PlayerId, id: EventId, mut pick: impl FnMut(&ChoiceRequest, usize) -> Vec<u16>) -> (Game, Vec<ChoiceRequest>) {
    let mut answers: Vec<Answer> = Vec::new();
    let mut asked = Vec::new();
    loop {
        let mut g = sim.g.clone();
        let mut x = Exec { answers: answers.clone(), ..Default::default() };
        let r = {
            let mut cx = Cx::new(&mut g, &mut x);
            enter(&mut cx, who, id)
        };
        match r {
            Ok(()) => return (g, asked),
            Err(Interrupt::Suspend) => {
                let req = x.request.take().expect("suspended without a request");
                assert_eq!(req.player, who, "every choice of the event is its owner's: {req:?}");
                let picks = pick(&req, answers.len());
                answers.push(Answer { picks, fingerprint: fingerprint(&req), belt: None });
                asked.push(req);
            }
            Err(e) => panic!("event flow interrupted: {e:?}"),
        }
        assert!(answers.len() < 50, "event does not end");
    }
}

fn enter(cx: &mut Cx, who: PlayerId, id: EventId) -> sts2::core::exec::R {
    cx.run_mut().room_type = RoomType::Event;
    cx.run_mut().phase = Phase::Room;
    event::visit(cx, who, id)
}

/// The game at `id`'s first page for `who` (nothing answered).
fn first_page_for(sim: &Sim, who: PlayerId, id: EventId) -> Game {
    let mut g = sim.g.clone();
    let mut x = Exec::default();
    let r = {
        let mut cx = Cx::new(&mut g, &mut x);
        enter(&mut cx, who, id)
    };
    assert!(matches!(r, Err(Interrupt::Suspend)), "the event shows a page");
    assert_eq!(x.request.as_ref().unwrap().player, who);
    g
}

fn deck_ids(g: &Game, p: PlayerId) -> Vec<CardId> {
    g.player(p).deck.iter().map(|c| g.card(*c).id).collect()
}

#[test]
fn an_event_run_for_player_1_pays_player_1_only() {
    let sim = coop_run("MPEV1");
    let gold = [sim.g.player(P0).gold, sim.g.player(P1).gold];
    // TheLanternKey: RETURN_THE_KEY -> `PlayerCmd.GainGold(100, Owner)`.
    let (g, asked) = run_event_for(&sim, P1, EventId::TheLanternKey, |_, _| vec![0]);
    assert_eq!(asked.len(), 1);
    assert_eq!(g.player(P1).gold, gold[1] + 100);
    assert_eq!(g.player(P0).gold, gold[0], "the other player's gold is untouched");
}

#[test]
fn an_event_run_for_player_1_edits_player_1s_deck_only() {
    let sim = coop_run("MPEV2");
    let decks = [deck_ids(&sim.g, P0), deck_ids(&sim.g, P1)];
    // Wellspring: BATHE -> remove a card from the owner's deck, then a Guilty curse.
    let (g, asked) = run_event_for(&sim, P1, EventId::Wellspring, |req, n| {
        if n == 0 {
            vec![1]
        } else {
            for c in &req.cards {
                assert_eq!(sim.g.card(*c).owner, P1, "the removal offers the owner's cards");
            }
            vec![0]
        }
    });
    assert_eq!(asked.len(), 2);
    assert_eq!(deck_ids(&g, P0), decks[0], "the other player's deck is untouched");
    let d1 = deck_ids(&g, P1);
    assert_eq!(d1.len(), decks[1].len());
    assert_eq!(d1.iter().filter(|c| **c == CardId::Guilty).count(), 1);
}

#[test]
fn an_event_run_for_player_1_hurts_player_1_only() {
    let sim = coop_run("MPEV3");
    let hp = [sim.g.creature(P0.creature()).hp, sim.g.creature(P1.creature()).hp];
    let max_hp = [sim.g.creature(P0.creature()).max_hp, sim.g.creature(P1.creature()).max_hp];
    // DenseVegetation: TRUDGE_ON -> 8 unblockable damage to `Owner.Creature`, gold to `Owner`.
    let gold0 = sim.g.player(P0).gold;
    let (g, _) = run_event_for(&sim, P1, EventId::DenseVegetation, |_, _| vec![0]);
    assert_eq!(g.creature(P1.creature()).hp, hp[1] - 8);
    assert_eq!(g.creature(P0.creature()).hp, hp[0]);
    assert_eq!(g.creature(P0.creature()).max_hp, max_hp[0]);
    assert_eq!(g.player(P0).gold, gold0);
    assert!(g.player(P1).gold > sim.g.player(P1).gold);
}

#[test]
fn war_historian_repy_takes_every_key_and_gives_one_reward_with_two_players() {
    // `RemoveLanternKeysForInitialChoice`: `Players.Count > 1` removes every key, and
    // `ShouldGetSecondReward` is `Players.Count <= 1`.
    let mut sim = coop_run("MPEV4");
    for _ in 0..2 {
        run::add_starting_card(&mut sim.g, P1, CardId::LanternKey);
    }
    let (g, asked) = run_event_for(&sim, P1, EventId::WarHistorianRepy, |_, _| vec![0]);
    assert_eq!(asked.len(), 1, "no second reward with two players");
    assert!(!deck_ids(&g, P1).contains(&CardId::LanternKey), "every key is removed");
    assert!(g.player(P1).relics.iter().any(|r| r.id == RelicId::HistoryCourse));
    assert!(!g.player(P0).relics.iter().any(|r| r.id == RelicId::HistoryCourse));

    // One player: the first key only, then the second reward.
    let mut solo = solo_run("MPEV4");
    for _ in 0..2 {
        run::add_starting_card(&mut solo.g, P0, CardId::LanternKey);
    }
    let (g, asked) = run_event_for(&solo, P0, EventId::WarHistorianRepy, |req, n| if n < 2 { vec![0] } else { vec![0; req.min as usize] });
    assert!(asked.len() >= 2, "the second reward is offered with one player");
    assert!(!deck_ids(&g, P0).contains(&CardId::LanternKey));
}

#[test]
fn battleworn_dummy_scales_the_dummies_hp_for_the_party() {
    let coop = coop_run("MPEV5");
    let solo = solo_run("MPEV5");
    let g2 = first_page_for(&coop, P1, EventId::BattlewornDummy);
    let g1 = first_page_for(&solo, P0, EventId::BattlewornDummy);
    for key in ["Setting1Hp", "Setting2Hp", "Setting3Hp"] {
        assert_eq!(event::var(&g2, key), event::var(&g1, key) * Dec::from_i32(2), "{key}");
    }
}

#[test]
fn event_gates_check_every_player() {
    let mut sim = coop_run("MPEV6");
    // `Players.All(p => p.Gold >= 44)` (WhisperingHollow).
    sim.g.player_mut(P0).gold = 500;
    sim.g.player_mut(P1).gold = 500;
    assert!(event_b(EventId::WhisperingHollow).is_allowed(&sim.g));
    sim.g.player_mut(P1).gold = 10;
    assert!(!event_b(EventId::WhisperingHollow).is_allowed(&sim.g), "one poor player bars the event");
    // `Players.All(p => p.Creature.CurrentHp > 5)` (TrashHeap).
    sim.g.creature_mut(P1.creature()).hp = 3;
    assert!(!event_b(EventId::TrashHeap).is_allowed(&sim.g));
    // DenseVegetation: `Players.Count == 1` allows it; otherwise every player needs HP above the loss.
    assert!(!event_b(EventId::DenseVegetation).is_allowed(&sim.g));
    sim.g.creature_mut(P1.creature()).hp = 30;
    assert!(event_b(EventId::DenseVegetation).is_allowed(&sim.g));
    // FakeMerchant: never with more than one player.
    sim.g.act_index = 1;
    assert!(!event_b(EventId::FakeMerchant).is_allowed(&sim.g));

    let mut solo = solo_run("MPEV6");
    solo.g.creature_mut(P0.creature()).hp = 3;
    assert!(event_b(EventId::DenseVegetation).is_allowed(&solo.g), "always allowed alone");
    solo.g.act_index = 1;
    solo.g.player_mut(P0).gold = 500;
    assert!(event_b(EventId::FakeMerchant).is_allowed(&solo.g));
}
