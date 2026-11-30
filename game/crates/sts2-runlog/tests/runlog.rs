//! The guarantees the run-log format makes (see the crate's README), checked on real runs.

use std::collections::HashMap;

use sts2::CharacterId;
use sts2_runlog::augments::AugmentSpec;
use sts2_runlog::policy::{self, Recorded, Replay};
use sts2_runlog::*;

const CHARS: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];

fn spec(run_id: u64, characters: Vec<CharacterId>) -> RunSpec {
    RunSpec { run_id, seed: format!("RUNLOG{run_id}"), characters, ascension: 0, max_steps: 20_000, max_wall: None, augments: Vec::new() }
}

fn run(policy: &str, run_id: u64, characters: Vec<CharacterId>) -> RunDoc {
    run_with(policy, &[], run_id, characters)
}

fn run_with(policy: &str, augments: &[&str], run_id: u64, characters: Vec<CharacterId>) -> RunDoc {
    let mut p = policy::by_name(policy).unwrap();
    let mut s = spec(run_id, characters);
    s.augments = augments.iter().map(|a| AugmentSpec::parse(a).unwrap()).collect();
    play("test", &s, p.as_mut(), Options::default())
}

/// Every step, wherever it was filed, as (step, player, legal, taken).
fn filed_steps(d: &RunDoc) -> Vec<(u64, u8, &StepInfo)> {
    let mut out = Vec::new();
    for f in &d.floors {
        for it in &f.items {
            match it {
                Item::Decision(x) => out.extend(x.steps.iter().map(|s| (s.step, x.player, s))),
                Item::Combat(c) => out.extend(c.actions.iter().map(|a| (a.info.step, a.player, &a.info))),
                Item::Step(s) => out.push((s.info.step, s.player, &s.info)),
            }
        }
    }
    out
}

fn check(d: &RunDoc) {
    let s = &d.summary;
    assert_eq!(d.actions.len() as u64, s.steps);

    // Every step is filed exactly once, in order, and agrees with the action list.
    let filed = filed_steps(d);
    let mut seen: Vec<u64> = filed.iter().map(|x| x.0).collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..s.steps).collect::<Vec<_>>(), "run {}: steps filed", d.header.run_id);
    for (step, player, info) in &filed {
        let (p, code) = &d.actions[*step as usize];
        assert_eq!(p, player, "step {step}");
        assert!((info.taken as usize) < info.legal.len(), "step {step}: taken out of range");
        assert_eq!(&info.legal[info.taken as usize], code, "step {step}");
        assert!(info.legal.iter().all(|l| codes::decode(l).is_some()), "step {step}: bad code in {:?}", info.legal);
    }

    // The moment between acts is merged into the floor before it unless something was filed on it.
    assert!(d.floors.iter().all(|f| f.room != "ActStart" || !f.items.is_empty()), "an empty act-start floor survived");

    // Floors chain: each one starts where the last one ended.
    for w in d.floors.windows(2) {
        assert_eq!(w[0].exit, w[1].enter, "floor {} -> {}", w[0].floor, w[1].floor);
        assert!(w[0].steps[1] <= w[1].steps[0] + 1);
    }

    let mut fights = 0;
    for f in &d.floors {
        for it in &f.items {
            match it {
                Item::Decision(x) => {
                    // Every option a step could select is listed.
                    for st in &x.steps {
                        for l in &st.legal {
                            if let Some(sts2::Action::Select { idx }) = codes::decode(l) {
                                assert!((idx as usize) < x.options.len(), "floor {}: {} option {idx} of {}", f.floor, x.kind, x.options.len());
                            }
                        }
                    }
                    assert!(x.picked.iter().all(|&i| (i as usize) < x.options.len()));
                    // Event pages have their text.
                    assert_eq!(x.kind == "Event", x.page.is_some(), "floor {}: {} page", f.floor, x.kind);
                    assert!(x.closing.is_none() || x.kind == "Event");
                    assert!(!(x.skipped && !x.picked.is_empty()));
                }
                Item::Combat(c) => {
                    assert_eq!(c.idx, fights);
                    fights += 1;
                    assert!(["win", "loss", "unfinished"].contains(&c.result.as_str()));
                    for p in &c.players {
                        assert!(p.damage_dealt >= 0 && p.damage_taken >= 0);
                        // A player's damage is exactly what its sources did.
                        assert_eq!(p.sources.iter().map(|s| s.damage).sum::<i64>(), p.damage_dealt, "fight {}: seat {} sources", c.idx, p.seat);
                    }
                    // Block given (by sources) is block received, over the whole party.
                    let given: i64 = c.players.iter().flat_map(|p| &p.sources).chain(&c.enemy_sources).map(|s| s.block).sum();
                    assert_eq!(given, c.players.iter().map(|p| p.block_gained).sum::<i64>(), "fight {}: block", c.idx);
                    // Every hit and every block says what did it (game rules, like the co-op
                    // revive at the end of a fight, can heal without a source).
                    for e in c.start_events.iter().chain(c.actions.iter().flat_map(|a| &a.events)) {
                        if matches!(e.ev, Ev::Damage { .. } | Ev::Block { .. }) {
                            assert!(e.by.is_some(), "fight {}: {:?} has no source", c.idx, e.ev);
                        }
                    }
                    // The first action of a fight has every player's pile contents.
                    if let Some(a) = c.actions.first() {
                        assert!(a.state.players.iter().all(|p| p.piles.is_some()));
                    }
                    // The first action has every player's relics.
                    if let Some(a) = c.actions.first() {
                        assert!(a.state.players.iter().all(|p| p.relics.is_some()));
                    }
                    let deck_copies: Vec<u32> = f.enter.iter().chain(&f.exit).flat_map(|p| p.deck.iter().map(|c| c.copy)).collect();
                    for a in &c.actions {
                        for p in &a.state.players {
                            for h in &p.hand {
                                assert!(d.glossary.cards.contains_key(&h.card), "{} missing from glossary", h.card);
                                // A hand card's copy is one of the deck's around the fight.
                                if let Some(n) = h.copy {
                                    assert!(deck_copies.contains(&n), "fight {}: hand copy {n} not in the deck", c.idx);
                                }
                            }
                        }
                        // Attack damage is given against every player.
                        for e in &a.state.enemies {
                            for i in &e.intents {
                                assert!(i.damage.is_empty() || i.damage.len() == a.state.players.len(), "fight {}: {:?}", c.idx, i);
                            }
                        }
                        if a.kind == "play" {
                            assert!(a.card.is_some());
                            assert!(a.events.iter().any(|e| matches!(e.ev, Ev::Play { .. })), "a play with no play event");
                        }
                    }
                }
                Item::Step(_) => {}
            }
        }
        for p in f.enter.iter().chain(&f.exit) {
            for c in &p.deck {
                assert!(d.glossary.cards.contains_key(&c.key), "{} missing from glossary", c.key);
            }
            for r in &p.relics {
                assert!(d.glossary.relics.contains_key(&r.key), "{} missing from glossary", r.key);
            }
        }
    }
    assert_eq!(fights, s.combats);

    // Deck copies: unique within a snapshot, and a copy keeps its card (only upgrades change it).
    let mut card_of: HashMap<u32, String> = HashMap::new();
    for f in &d.floors {
        for p in f.enter.iter().chain(&f.exit) {
            let mut copies: Vec<u32> = p.deck.iter().map(|c| c.copy).collect();
            copies.sort_unstable();
            copies.dedup();
            assert_eq!(copies.len(), p.deck.len(), "floor {}: a copy number used twice", f.floor);
            for c in &p.deck {
                let base = c.key.split('+').next().unwrap().to_string();
                let was = card_of.entry(c.copy).or_insert_with(|| base.clone());
                assert_eq!(*was, base, "copy {} changed card", c.copy);
            }
        }
    }
    for p in &s.players {
        assert_eq!(p.sources.iter().map(|x| x.damage).sum::<i64>(), p.damage_dealt, "run sources of seat {}", p.seat);
    }
    if s.outcome == "defeat" {
        assert!(s.death.is_some());
    }

    // Maps: the path is made of the act's points.
    for a in &d.acts {
        for p in &a.path {
            assert!(a.points.iter().any(|q| q.col == p.col && q.row == p.row), "act {} path point {},{}", a.act, p.col, p.row);
        }
    }

    // JSON round trip (the wall time aside: serde_json does not parse every float exactly).
    let mut back: RunDoc = serde_json::from_str(&serde_json::to_string(d).unwrap()).unwrap();
    back.summary.wall_ms = d.summary.wall_ms;
    assert_eq!(&back, d);
}

#[test]
fn solo_runs_follow_the_format() {
    for id in 0..12 {
        check(&run("mix", id, vec![CHARS[id as usize % 5]]));
    }
}

#[test]
fn coop_runs_follow_the_format() {
    let d = run("greedy", 3, vec![CharacterId::Ironclad, CharacterId::Defect, CharacterId::Silent]);
    check(&d);
    let first = d.floors.iter().flat_map(|f| &f.items).find_map(|it| if let Item::Combat(c) = it { Some(c) } else { None }).expect("a fight");
    assert_eq!(first.players.len(), 3);
    for p in &first.players {
        assert!(p.cards_played > 0, "player {} played nothing", p.seat);
    }
}

#[test]
fn a_long_run_reaches_later_acts() {
    let d = run_with("greedy", &["tanky"], 1, vec![CharacterId::Silent]);
    assert_eq!(d.header.policy.name, "greedy");
    assert_eq!(d.header.augments.len(), 1);
    assert_eq!((d.header.augments[0].name.as_str(), d.header.augments[0].affects.clone()), ("tanky", vec!["hp".to_string()]));
    check(&d);
    assert!(d.acts.len() >= 2, "tanky run stayed in act {}", d.acts.len());
    // The map choice that led to a floor is that floor's first item (the run's first floor is
    // entered without one).
    let travelled = d.floors.iter().skip(1).filter(|f| f.coord.is_some()).count();
    let led = d.floors.iter().filter(|f| matches!(f.items.first(), Some(Item::Decision(x)) if x.kind == "Map")).count();
    assert_eq!(travelled, led);
}

#[test]
fn replay_reproduces_the_document() {
    for (id, policy, chars) in [(2, "random", vec![CharacterId::Regent]), (5, "greedy", vec![CharacterId::Ironclad, CharacterId::Necrobinder]), (7, "mix", vec![CharacterId::Defect])] {
        let want = run(policy, id, chars.clone());
        let augments = want.header.augments.iter().map(|a| AugmentSpec::from_record(a).unwrap()).collect();
        let rec = Recorded { policy: want.header.policy.clone(), augments, actions: want.actions.clone() };
        let mut p = Replay::new(HashMap::from([(id, rec)]));
        let mut s = spec(id, chars);
        s.max_steps = want.summary.steps;
        let mut got = play("test", &s, &mut p, Options::default());
        got.summary.wall_ms = want.summary.wall_ms;
        assert_eq!(got, want, "run {id}");
    }
}

#[test]
fn mix_makes_one_run_in_eight_tanky() {
    let d = run("mix", 7, vec![CharacterId::Defect]);
    assert_eq!(d.header.policy.name, "greedy");
    assert_eq!(d.header.augments.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), vec!["tanky"]);
    assert!(run("mix", 6, vec![CharacterId::Defect]).header.augments.is_empty());
}

/// A staged fight with no run around it (the RL environment's combat mode): one floor, no map,
/// and the outcome is the fight's.
#[test]
fn sandbox_fights_are_recorded() {
    use sts2::*;
    sts2::init();
    let mut wins = 0;
    for seed in 0..6u64 {
        let mut sim = Sim::sandbox(&SandboxSpec::new(&format!("SANDBOX{seed}"), CharacterId::Ironclad));
        sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
        let mut rec = Recorder::new("test", seed, &mut sim);
        let mut steps = 0u64;
        // Play a card when possible (so the fight usually ends), otherwise anything.
        while steps < 2_000 && !matches!(sim.context(), Context::CombatOver { .. } | Context::GameOver) {
            let who = sim.default_actor();
            let legal = sim.legal_actions_for(who).to_vec();
            if legal.is_empty() {
                break;
            }
            let plays: Vec<_> = legal.iter().copied().filter(|a| matches!(a, Action::PlayCard { .. })).collect();
            let a = if plays.is_empty() { legal[(steps as usize * 7) % legal.len()] } else { plays[(steps as usize * 3) % plays.len()] };
            rec.before(&sim, who, &legal, &a, steps);
            sim.step_as(who, a);
            steps += 1;
            rec.after(&mut sim);
        }
        let policy = PolicyInfo { name: "test".into(), kind: "scripted".into(), details: None };
        let d = rec.finish(&sim, policy, Vec::new(), steps, 0.0);
        check(&d);
        assert!(d.acts.is_empty(), "a sandbox has no map");
        assert_eq!(d.floors.len(), 1);
        let fight = d.floors[0].items.iter().find_map(|it| if let Item::Combat(c) = it { Some(c) } else { None }).expect("the fight");
        match d.summary.outcome.as_str() {
            "victory" => {
                assert_eq!(fight.result, "win");
                wins += 1;
            }
            "defeat" => assert_eq!(fight.result, "loss"),
            o => panic!("seed {seed}: unexpected outcome {o} (fight {})", fight.result),
        }
    }
    assert!(wins > 0, "a starter Ironclad should beat a weak Nibbit sometimes");
}

/// Relics that only change a number the engine asks for (Ring of the Snake's extra draws) show as
/// modifiers of the event they changed.
#[test]
fn modifier_only_relics_are_credited() {
    let d = run("greedy", 4, vec![CharacterId::Silent]);
    check(&d);
    let fight = d.floors.iter().flat_map(|f| &f.items).find_map(|it| if let Item::Combat(c) = it { Some(c) } else { None }).expect("a fight");
    let ring = |s: &Source| s.kind == "relic" && s.id == "RingOfTheSnake";
    let draw = fight.start_events.iter().chain(fight.actions.iter().flat_map(|a| &a.events)).find(|e| matches!(e.ev, Ev::HandDraw { .. })).expect("a modified hand draw");
    assert!(matches!(draw.ev, Ev::HandDraw { seat: 0, count: 7 }), "{:?}", draw.ev);
    assert!(draw.mods.iter().any(ring), "{:?}", draw.mods);
    let stat = d.summary.players[0].sources.iter().find(|s| s.kind == "relic" && s.id == "RingOfTheSnake").expect("Ring of the Snake in the run's sources");
    assert!(stat.modified as usize >= d.summary.combats as usize, "{stat:?}");
}
