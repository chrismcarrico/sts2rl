//! Run layer vs the ORIGINAL game code (`game/oracle`, goldens `run_setup.json` / `rolls.json`): the part that
//! needs no content. This crate cannot depend on the content crates, so the tests here install a registry
//! in which every model is the inert `Unported` stub (no hooks, every relic allowed) and only check what
//! does not depend on content behaviour: act selection, room generation, the freshly populated relic grab
//! bags, event rng seeds, unknown-room odds and the potion factory.
//!
//! The same checks and everything that does need content (`RelicModel.IsAllowed`, rewards, merchant) run
//! against the real registry in `crates/sts2/tests/golden_run.rs`.
//! Regenerate: `cd game/oracle && dotnet run --project oracle.csproj -- ../crates/sts2-core/tests/golden --run-only`.

use serde_json::Value;
use sts2_core::dotnet::Rng;
use sts2_core::exec::{Cx, Exec};
use sts2_core::gen::*;
use sts2_core::run::types::*;
use sts2_core::run::{self, odds, relic_bag};
use sts2_core::state::*;
use sts2_core::types::*;

fn load(name: &str) -> Value {
    let p = format!("{}/tests/golden/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn fresh(seed: &str, ch: CharacterId, asc: u8) -> Game {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| sts2_core::registry::install(sts2_core::registry::Registry::new()));
    let mut g = run::new_run_game(seed, ch, asc);
    let mut x = Exec::default();
    run::start_run(&mut Cx::new(&mut g, &mut x)).expect("start_run raised a choice");
    g
}

/// The 12 run streams in `RunRngType` order, then Rewards, Shops, Transformations.
fn counters(g: &Game) -> Vec<i64> {
    g.rngs.iter().chain(g.players[0].rngs.iter()).map(|r| r.counter() as i64).collect()
}
fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}
fn table(g: &Value, key: &str) -> Vec<String> {
    g[key].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
}
fn names<'a>(table: &'a [String], v: &Value) -> Vec<&'a str> {
    v.as_array().unwrap().iter().map(|i| table[i.as_u64().unwrap() as usize].as_str()).collect()
}
fn case(c: &Value) -> (&str, CharacterId, u8, String) {
    let seed = c["seed"].as_str().unwrap();
    let ch = CharacterId::from_name(c["character"].as_str().unwrap()).unwrap();
    let asc = c["ascension"].as_u64().unwrap() as u8;
    (seed, ch, asc, format!("seed={seed} character={ch:?} ascension={asc}"))
}
fn bag_full(bag: &RelicGrabBag) -> Vec<(String, Vec<&'static str>)> {
    bag.deques.iter().map(|(r, d)| (format!("{r:?}"), d.iter().map(|x| x.slug()).collect())).collect()
}
fn bag_full_golden<'a>(relics: &'a [String], v: &Value) -> Vec<(String, Vec<&'a str>)> {
    v.as_array().unwrap().iter().map(|d| (d[0].as_str().unwrap().to_string(), names(relics, &d[1]))).collect()
}

/// `ActModel.GetRandomList`, `RunManager.GenerateRooms` / `ActModel.GenerateRooms` and both `RelicGrabBag.Populate`.
#[test]
fn run_setup_matches_oracle() {
    let g = load("run_setup.json");
    let (relics, events, encounters) = (table(&g, "relics"), table(&g, "events"), table(&g, "encounters"));
    let cases = g["cases"].as_array().unwrap();
    assert!(cases.len() >= 800);
    for c in cases {
        let (seed, ch, asc, ctx) = case(c);
        let game = fresh(seed, ch, asc);
        let run = game.run();
        let acts = g["blobs"][c["acts"].as_u64().unwrap() as usize].as_array().unwrap();
        assert_eq!(acts.iter().map(|a| a["act"].as_str().unwrap()).collect::<Vec<_>>(), run.acts.iter().map(|a| a.id.name()).collect::<Vec<_>>(), "acts chosen: {ctx}");
        for (e, a) in acts.iter().zip(run.acts.iter()) {
            let here = format!("{ctx} act={:?}", a.id);
            assert_eq!(names(&events, &e["shared_ancient_subset"]), a.shared_ancient_subset.iter().map(|x| x.slug()).collect::<Vec<_>>(), "shared ancient subset: {here}");
            assert_eq!(names(&events, &e["events"]), a.events.iter().map(|x| x.slug()).collect::<Vec<_>>(), "events: {here}");
            assert_eq!(names(&encounters, &e["normal"]), a.normal_encounters.iter().map(|x| x.slug()).collect::<Vec<_>>(), "normal encounters: {here}");
            assert_eq!(names(&encounters, &e["elite"]), a.elite_encounters.iter().map(|x| x.slug()).collect::<Vec<_>>(), "elite encounters: {here}");
            assert_eq!(Some(encounters[e["boss"].as_u64().unwrap() as usize].as_str()), a.boss.map(|x| x.slug()), "boss: {here}");
            assert_eq!(e["second_boss"].as_u64().map(|i| encounters[i as usize].as_str()), a.second_boss.map(|x| x.slug()), "second boss: {here}");
            assert_eq!(Some(events[e["ancient"].as_u64().unwrap() as usize].as_str()), a.ancient.map(|x| x.slug()), "ancient: {here}");
        }
        assert_eq!(bag_full_golden(&relics, &g["blobs"][c["shared_bag"].as_u64().unwrap() as usize]), bag_full(&run.shared_bag), "shared relic grab bag: {ctx}");
        assert_eq!(bag_full_golden(&relics, &g["blobs"][c["player_bag"].as_u64().unwrap() as usize]), bag_full(&game.players[0].relic_bag), "player relic grab bag: {ctx}");
        assert_eq!(c["started_with_neow"].as_bool().unwrap(), run.started_with_neow, "started with neow: {ctx}");
        assert_eq!(c["max_potions"].as_u64().unwrap() as usize, game.players[0].potions.len(), "max potion count: {ctx}");
        assert_eq!(ints(&c["counters"]), counters(&game), "rng counters after setup: {ctx}");
    }
}

/// `new Rng(player, eventId)`: `(uint)((int)runSeed + playerSlot + hash(Id.Entry))`.
#[test]
fn event_rngs_match_oracle() {
    let g = load("run_setup.json");
    let events = table(&g, "events");
    for e in g["event_rngs"].as_array().unwrap() {
        let seed = e["seed"].as_str().unwrap();
        let game = fresh(seed, CharacterId::Ironclad, 0);
        for (slug, exp) in events.iter().zip(e["rngs"].as_array().unwrap()) {
            let id = EventId::from_slug(slug).unwrap_or_else(|| panic!("unknown event {slug}"));
            let s = run::event_seed(&game, PlayerId::P0, id);
            assert_eq!(exp[0].as_i64().unwrap(), s as i64, "event rng seed: seed={seed} event={slug}");
            assert_eq!(exp[1].as_i64().unwrap(), Rng::new(s).next_int(1_000_000) as i64, "first roll: seed={seed} event={slug}");
        }
    }
}

/// 40 `UnknownMapPointOdds.Roll`: no blacklist, `[Shop]` every time, `[Shop]` on every third roll.
#[test]
fn unknown_room_rolls_match_oracle() {
    let gold = load("rolls.json");
    let mut ran = 0;
    for c in gold["cases"].as_array().unwrap() {
        let (seed, ch, asc, ctx) = case(c);
        for (key, mode) in [("unknown", 0), ("unknown_shop_blacklist", 1), ("unknown_mixed", 2)] {
            let e = &c[key];
            if e.is_null() {
                continue;
            }
            ran += 1;
            let mut g = fresh(seed, ch, asc);
            let mut got = Vec::new();
            for i in 0..40 {
                let shop = mode == 1 || (mode == 2 && i % 3 == 0);
                let blacklist: &[RoomType] = if shop { &[RoomType::Shop] } else { &[] };
                got.push(odds::roll_unknown_room_type(&mut g, blacklist) as i64);
            }
            assert_eq!(ints(&e["rolls"]), got, "UnknownMapPointOdds.Roll: {ctx} script={key}");
            assert_eq!(ints(&e["odds"]), g.run().unknown_odds.iter().map(|b| *b as i64).collect::<Vec<_>>(), "odds after the rolls (f32 bits): {ctx} script={key}");
            assert_eq!(ints(&e["counters"]), counters(&g), "rng counters: {ctx} script={key}");
        }
    }
    assert!(ran >= 600);
}

/// `PotionFactory`: out of combat (reward and shop rngs), in combat, and with a blacklist.
#[test]
fn potion_rolls_match_oracle() {
    let gold = load("rolls.json");
    let potions_t = table(&gold, "potions");
    let slugs = |v: &[Option<PotionId>]| v.iter().map(|p| p.map_or("-", |p| p.slug())).collect::<Vec<_>>();
    let mut ran = 0;
    for c in gold["cases"].as_array().unwrap() {
        let (seed, ch, asc, ctx) = case(c);
        let e = &c["potions"];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let mut g = fresh(seed, ch, asc);
        let got: Vec<Option<PotionId>> =
            (0..30).map(|_| run::with_rng(&mut g, RngSel::Player(PlayerId::P0, PStream::Rewards), |g, r| relic_bag::create_random_potion_out_of_combat(g, PlayerId::P0, r, &[]))).collect();
        assert_eq!(names(&potions_t, &e["rewards"]), slugs(&got), "CreateRandomPotionOutOfCombat (rewards rng): {ctx}");
        for (n, exp) in e["shops"].as_array().unwrap().iter().enumerate() {
            let got = run::with_rng(&mut g, RngSel::Player(PlayerId::P0, PStream::Shops), |g, r| relic_bag::create_random_potions(relic_bag::potion_options(g, PlayerId::P0, &[]), 3, r));
            assert_eq!(names(&potions_t, exp), slugs(&got), "CreateRandomPotionsOutOfCombat(3) #{n} (shops rng): {ctx}");
        }
        let got: Vec<Option<PotionId>> = (0..20)
            .map(|_| run::with_rng(&mut g, RngSel::Run(Stream::CombatPotionGeneration), |g, r| relic_bag::create_random_potion_in_combat(g, PlayerId::P0, r, &[])))
            .collect();
        assert_eq!(names(&potions_t, &e["combat"]), slugs(&got), "CreateRandomPotionInCombat: {ctx}");
        let blacklist: Vec<PotionId> = names(&potions_t, &e["blacklist"]).iter().map(|s| PotionId::from_slug(s).unwrap()).collect();
        let every_third: Vec<PotionId> = relic_bag::potion_options(&g, PlayerId::P0, &[]).into_iter().step_by(3).collect();
        assert_eq!(blacklist, every_third, "GetPotionOptions order (every third option): {ctx}");
        let got: Vec<Option<PotionId>> =
            (0..10).map(|_| run::with_rng(&mut g, RngSel::Run(Stream::Niche), |g, r| relic_bag::create_random_potion_out_of_combat(g, PlayerId::P0, r, &blacklist))).collect();
        assert_eq!(names(&potions_t, &e["blacklisted"]), slugs(&got), "CreateRandomPotionOutOfCombat with a blacklist: {ctx}");
        assert_eq!(ints(&e["counters"]), counters(&g), "rng counters: {ctx}");
    }
    assert!(ran > 0);
}
