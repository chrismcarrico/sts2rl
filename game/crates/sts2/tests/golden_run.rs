//! The run layer (run setup, reward / relic / potion / shop rolls) must match the ORIGINAL game code
//! per seed: `game/oracle` compiles the decompiled factories, odds, grab bag and merchant classes
//! verbatim and records what they produce (`sts2-core/tests/golden/{run_setup,rolls}.json`).
//!
//! These tests need the content registry (`RelicModel.IsAllowed`, hooks), so they live here; the
//! registry-free subset is also checked in `sts2-core/tests/golden_run.rs`.
//! Regenerate the goldens with `cd game/oracle && dotnet run --project oracle.csproj -- ../crates/sts2-core/tests/golden --run-only`.

use std::sync::OnceLock;

use sts2::core::exec::{Cx, Exec};
use sts2::core::factory;
use sts2::core::gen::*;
use sts2::core::hooks::RoomInfo;
use sts2::core::map::MapPointType;
use sts2::core::run::types::*;
use sts2::core::run::{self, odds, relic_bag, rewards, shop};
use sts2::core::state::*;
use sts2::core::types::*;

// ------------------------------------------------------------------ a minimal JSON reader
// (this crate has no JSON dependency; the goldens only contain objects, arrays, strings, integers, bools and null)

#[derive(Debug)]
enum J {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

static NULL: J = J::Null;

impl J {
    fn parse(text: &str) -> J {
        let b = text.as_bytes();
        let mut p = 0;
        let v = Self::value(b, &mut p);
        assert!(b[p..].iter().all(|c| c.is_ascii_whitespace()), "trailing JSON");
        v
    }
    fn ws(b: &[u8], p: &mut usize) {
        while *p < b.len() && b[*p].is_ascii_whitespace() {
            *p += 1;
        }
    }
    fn string(b: &[u8], p: &mut usize) -> String {
        assert_eq!(b[*p], b'"');
        *p += 1;
        let start = *p;
        while b[*p] != b'"' {
            assert!(b[*p] != b'\\', "escapes are not used by the goldens");
            *p += 1;
        }
        let s = std::str::from_utf8(&b[start..*p]).unwrap().to_string();
        *p += 1;
        s
    }
    fn value(b: &[u8], p: &mut usize) -> J {
        Self::ws(b, p);
        match b[*p] {
            b'{' => {
                *p += 1;
                let mut v = Vec::new();
                loop {
                    Self::ws(b, p);
                    if b[*p] == b'}' {
                        *p += 1;
                        break;
                    }
                    if b[*p] == b',' {
                        *p += 1;
                        continue;
                    }
                    let k = Self::string(b, p);
                    Self::ws(b, p);
                    assert_eq!(b[*p], b':');
                    *p += 1;
                    v.push((k, Self::value(b, p)));
                }
                J::Obj(v)
            }
            b'[' => {
                *p += 1;
                let mut v = Vec::new();
                loop {
                    Self::ws(b, p);
                    if b[*p] == b']' {
                        *p += 1;
                        break;
                    }
                    if b[*p] == b',' {
                        *p += 1;
                        continue;
                    }
                    v.push(Self::value(b, p));
                }
                J::Arr(v)
            }
            b'"' => J::Str(Self::string(b, p)),
            b't' => {
                *p += 4;
                J::Bool(true)
            }
            b'f' => {
                *p += 5;
                J::Bool(false)
            }
            b'n' => {
                *p += 4;
                J::Null
            }
            _ => {
                let start = *p;
                while *p < b.len() && (b[*p] == b'-' || b[*p].is_ascii_digit()) {
                    *p += 1;
                }
                J::Num(std::str::from_utf8(&b[start..*p]).unwrap().parse().expect("integer"))
            }
        }
    }
    fn i(&self) -> i64 {
        match self {
            J::Num(n) => *n,
            other => panic!("not a number: {other:?}"),
        }
    }
    fn s(&self) -> &str {
        match self {
            J::Str(s) => s,
            other => panic!("not a string: {other:?}"),
        }
    }
    fn b(&self) -> bool {
        match self {
            J::Bool(b) => *b,
            other => panic!("not a bool: {other:?}"),
        }
    }
    fn arr(&self) -> &[J] {
        match self {
            J::Arr(v) => v,
            other => panic!("not an array: {other:?}"),
        }
    }
    fn is_null(&self) -> bool {
        matches!(self, J::Null)
    }
    fn ints(&self) -> Vec<i64> {
        self.arr().iter().map(|v| v.i()).collect()
    }
}
impl std::ops::Index<&str> for J {
    type Output = J;
    fn index(&self, k: &str) -> &J {
        match self {
            J::Obj(v) => v.iter().find(|(key, _)| key == k).map(|(_, v)| v).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
}
impl std::ops::Index<usize> for J {
    type Output = J;
    fn index(&self, i: usize) -> &J {
        &self.arr()[i]
    }
}

fn load(name: &str) -> J {
    let p = format!("{}/../sts2-core/tests/golden/{name}", env!("CARGO_MANIFEST_DIR"));
    J::parse(&std::fs::read_to_string(p).unwrap())
}
fn rolls() -> &'static J {
    static G: OnceLock<J> = OnceLock::new();
    G.get_or_init(|| load("rolls.json"))
}
fn setup() -> &'static J {
    static G: OnceLock<J> = OnceLock::new();
    G.get_or_init(|| load("run_setup.json"))
}

// ------------------------------------------------------------------ shared helpers

/// A fresh run exactly as the oracle builds it: `new_run_game` (acts chosen) + `start_run`
/// (`InitializeNewRun`, `GenerateRooms`, act 1 map), stopped before the first room.
fn fresh(seed: &str, ch: CharacterId, asc: u8) -> Game {
    sts2::init();
    let mut g = run::new_run_game(seed, ch, asc);
    let mut x = Exec::default();
    run::start_run(&mut Cx::new(&mut g, &mut x)).expect("start_run raised a choice");
    g
}

/// The 12 run streams in `RunRngType` order, then Rewards, Shops, Transformations.
fn counters(g: &Game) -> Vec<i64> {
    g.rngs.iter().chain(g.players[0].rngs.iter()).map(|r| r.counter() as i64).collect()
}

struct Case<'a> {
    j: &'a J,
    seed: &'a str,
    ch: CharacterId,
    asc: u8,
}
impl Case<'_> {
    fn ctx(&self) -> String {
        format!("seed={} character={:?} ascension={}", self.seed, self.ch, self.asc)
    }
    fn fresh(&self) -> Game {
        fresh(self.seed, self.ch, self.asc)
    }
}
fn cases(g: &'static J) -> Vec<Case<'static>> {
    g["cases"]
        .arr()
        .iter()
        .map(|j| Case { j, seed: j["seed"].s(), ch: CharacterId::from_name(j["character"].s()).unwrap(), asc: j["ascension"].i() as u8 })
        .collect()
}

fn table(g: &J, key: &str) -> Vec<String> {
    g[key].arr().iter().map(|v| v.s().to_string()).collect()
}
/// Golden model index (-1: none) -> entry slug.
fn name(table: &[String], idx: i64) -> &str {
    if idx < 0 {
        "-"
    } else {
        &table[idx as usize]
    }
}
fn names<'a>(table: &'a [String], v: &J) -> Vec<&'a str> {
    v.arr().iter().map(|i| name(table, i.i())).collect()
}

fn bag_full(bag: &RelicGrabBag) -> Vec<(String, Vec<&'static str>)> {
    bag.deques.iter().map(|(r, d)| (format!("{r:?}"), d.iter().map(|x| x.slug()).collect())).collect()
}
fn bag_full_golden<'a>(relics: &'a [String], v: &J) -> Vec<(String, Vec<&'a str>)> {
    v.arr().iter().map(|d| (d[0].s().to_string(), names(relics, &d[1]))).collect()
}
/// `[rarity, count, first, last]` per deque.
fn bag_fingerprint(bag: &RelicGrabBag) -> Vec<(String, usize, &'static str, &'static str)> {
    bag.deques.iter().map(|(r, d)| (format!("{r:?}"), d.len(), d.first().map_or("-", |x| x.slug()), d.last().map_or("-", |x| x.slug()))).collect()
}
fn bag_fingerprint_golden<'a>(relics: &'a [String], v: &J) -> Vec<(String, usize, &'a str, &'a str)> {
    v.arr().iter().map(|d| (d[0].s().to_string(), d[1].i() as usize, name(relics, d[2].i()), name(relics, d[3].i()))).collect()
}

fn relic_rarity(s: &str) -> RelicRarity {
    match s {
        "None" => RelicRarity::None,
        "Common" => RelicRarity::Common,
        "Uncommon" => RelicRarity::Uncommon,
        "Rare" => RelicRarity::Rare,
        "Shop" => RelicRarity::Shop,
        other => panic!("rarity {other}"),
    }
}
fn room_type(i: i64) -> RoomType {
    match i {
        1 => RoomType::Monster,
        2 => RoomType::Elite,
        3 => RoomType::Boss,
        other => panic!("room type {other}"),
    }
}

/// Flat `[slug, upgrade level, ...]` of created cards, as strings for readable diffs.
fn cards_of(g: &Game, cards: &[CardUid]) -> Vec<String> {
    cards.iter().map(|c| format!("{}+{}", g.card(*c).id.slug(), g.card(*c).upgrade)).collect()
}
fn cards_golden(table: &[String], flat: &[J]) -> Vec<String> {
    flat.chunks(2).map(|c| format!("{}+{}", name(table, c[0].i()), c[1].i())).collect()
}

// ------------------------------------------------------------------ run_setup.json

/// `ActModel.GetRandomList` (act selection), `RunManager.GenerateRooms` / `ActModel.GenerateRooms` (events, encounters,
/// bosses, ancients, shared-ancient subsets) and both `RelicGrabBag.Populate` results, plus what `InitializeNewRun` changes.
#[test]
fn run_setup_matches_oracle() {
    let g = setup();
    let relics = table(g, "relics");
    let events = table(g, "events");
    let encounters = table(g, "encounters");
    let cs = cases(g);
    assert!(cs.len() >= 800);
    for c in &cs {
        let ctx = c.ctx();
        let game = c.fresh();
        let run = game.run();
        let acts = g["blobs"][c.j["acts"].i() as usize].arr();
        assert_eq!(acts.iter().map(|a| a["act"].s()).collect::<Vec<_>>(), run.acts.iter().map(|a| a.id.name()).collect::<Vec<_>>(), "acts chosen: {ctx}");
        for (e, a) in acts.iter().zip(run.acts.iter()) {
            let here = format!("{ctx} act={:?}", a.id);
            assert_eq!(names(&events, &e["shared_ancient_subset"]), a.shared_ancient_subset.iter().map(|x| x.slug()).collect::<Vec<_>>(), "shared ancient subset: {here}");
            assert_eq!(names(&events, &e["events"]), a.events.iter().map(|x| x.slug()).collect::<Vec<_>>(), "events: {here}");
            assert_eq!(names(&encounters, &e["normal"]), a.normal_encounters.iter().map(|x| x.slug()).collect::<Vec<_>>(), "normal encounters: {here}");
            assert_eq!(names(&encounters, &e["elite"]), a.elite_encounters.iter().map(|x| x.slug()).collect::<Vec<_>>(), "elite encounters: {here}");
            assert_eq!(name(&encounters, e["boss"].i()), a.boss.map_or("-", |x| x.slug()), "boss: {here}");
            let second = if e["second_boss"].is_null() { "-" } else { name(&encounters, e["second_boss"].i()) };
            assert_eq!(second, a.second_boss.map_or("-", |x| x.slug()), "second boss: {here}");
            assert_eq!(name(&events, e["ancient"].i()), a.ancient.map_or("-", |x| x.slug()), "ancient: {here}");
        }
        assert_eq!(bag_full_golden(&relics, &g["blobs"][c.j["shared_bag"].i() as usize]), bag_full(&run.shared_bag), "shared relic grab bag: {ctx}");
        assert_eq!(bag_full_golden(&relics, &g["blobs"][c.j["player_bag"].i() as usize]), bag_full(&game.players[0].relic_bag), "player relic grab bag: {ctx}");
        assert_eq!(c.j["started_with_neow"].b(), run.started_with_neow, "started with neow: {ctx}");
        assert_eq!(c.j["max_potions"].i() as usize, game.players[0].potions.len(), "max potion count: {ctx}");
        let banes = game.players[0].deck.iter().filter(|u| game.card(**u).id == CardId::AscendersBane).count();
        assert_eq!(c.j["ascenders_bane"].i() as usize, banes, "Ascender's Bane: {ctx}");
        assert_eq!(c.j["counters"].ints(), counters(&game), "rng counters after setup: {ctx}");
    }
}

// ------------------------------------------------------------------ rolls.json

fn unknown_script(key: &str, mode: usize) {
    let mut ran = 0;
    for c in &cases(rolls()) {
        let ctx = format!("{} script={key}", c.ctx());
        let e = &c.j[key];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let mut g = c.fresh();
        let mut got = Vec::new();
        for i in 0..40 {
            let shop = mode == 1 || (mode == 2 && i % 3 == 0);
            let blacklist: &[RoomType] = if shop { &[RoomType::Shop] } else { &[] };
            got.push(odds::roll_unknown_room_type(&mut g, blacklist) as i64);
        }
        assert_eq!(e["rolls"].ints(), got, "UnknownMapPointOdds.Roll: {ctx}");
        assert_eq!(e["odds"].ints(), g.run().unknown_odds.iter().map(|b| *b as i64).collect::<Vec<_>>(), "odds after the rolls (f32 bits): {ctx}");
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {ctx}");
    }
    assert!(ran > 0);
}

/// 40 `UnknownMapPointOdds.Roll` with no blacklist.
#[test]
fn unknown_room_rolls_match_oracle() {
    unknown_script("unknown", 0);
}

/// ... with `[Shop]` blacklisted every time, and on every third roll.
#[test]
fn unknown_room_rolls_with_shop_blacklist_match_oracle() {
    unknown_script("unknown_shop_blacklist", 1);
    unknown_script("unknown_mixed", 2);
}

/// End-of-combat rewards for a scripted series of monster / elite / boss rooms over three acts:
/// `RewardsSet.GenerateRewardsFor` + `GenerateWithoutOffering` (potion odds roll, gold, potion, cards with upgrade
/// rolls, elite relic), with the card rarity offset and potion odds carried from room to room.
#[test]
fn room_rewards_match_oracle() {
    let gold = rolls();
    let (cards_t, relics_t, potions_t) = (table(gold, "cards"), table(gold, "relics"), table(gold, "potions"));
    let script: Vec<(i32, RoomType)> = gold["room_script"].arr().iter().map(|s| (s[0].i() as i32, room_type(s[1].i()))).collect();
    for c in &cases(gold) {
        let e = &c.j["rooms"];
        let mut g = c.fresh();
        for (n, ((act, rt), step)) in script.iter().zip(e["steps"].arr()).enumerate() {
            let ctx = format!("{} room #{n} act={act} {rt:?}", c.ctx());
            g.act_index = *act;
            let room = RoomInfo { room_type: *rt, encounter: None, is_combat: true };
            let mut x = Exec::default();
            let r = rewards::offer_for_combat_room_end(&mut Cx::new(&mut g, &mut x), PlayerId::P0, &room, true, 1.0, Vec::new());
            assert!(r.is_err(), "the rewards screen should be waiting for a choice: {ctx}");
            let offered = std::mem::take(&mut g.run_mut().offered_rewards);
            let (mut got_gold, mut got_potion, mut got_relic, mut got_cards) = (-1i64, "-", "-", Vec::new());
            for r in &offered {
                match r {
                    Reward::Gold { amount, .. } => got_gold = amount.expect("populated") as i64,
                    Reward::Potion { potion, .. } => got_potion = potion.expect("populated").slug(),
                    Reward::Relic { relic, .. } => got_relic = relic.expect("populated").slug(),
                    Reward::Card(cr) => got_cards = cards_of(&g, &cr.cards),
                    other => panic!("unexpected reward {other:?}: {ctx}"),
                }
            }
            let s = step.arr();
            assert_eq!(s[0].i(), got_gold, "gold: {ctx}");
            assert_eq!(name(&potions_t, s[1].i()), got_potion, "potion reward: {ctx}");
            assert_eq!(cards_golden(&cards_t, &s[5..]), got_cards, "card reward: {ctx}");
            assert_eq!(name(&relics_t, s[2].i()), got_relic, "relic reward: {ctx}");
            assert_eq!(s[3].i(), g.players[0].card_rarity_offset as i64, "card rarity offset after the room (f32 bits): {ctx}");
            assert_eq!(s[4].i(), g.players[0].potion_odds as i64, "potion odds after the room (f32 bits): {ctx}");
        }
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {}", c.ctx());
    }
}

/// `CardFactory.CreateForReward` with the non-room option sets (default odds, uniform odds, shop odds, a pool
/// filter, a custom pool with `ForceRarityOddsChange`, two pools).
#[test]
fn card_factory_rewards_match_oracle() {
    let gold = rolls();
    let cards_t = table(gold, "cards");
    let script = gold["card_factory_script"].arr();
    for c in &cases(gold) {
        let e = &c.j["card_factory"];
        let mut g = c.fresh();
        let pool = c.ch.def().card_pool.unwrap();
        for (n, (sc, step)) in script.iter().zip(e["steps"].arr()).enumerate() {
            let (kind, act, count) = (sc[0].s(), sc[1].i() as i32, sc[2].i() as usize);
            let ctx = format!("{} step #{n} {kind} act={act}", c.ctx());
            g.act_index = act;
            let options = match kind {
                "default_pool" => CardCreationOptions::for_non_combat_with_default_odds(vec![pool], CardFilter::None),
                "uniform_colorless" => CardCreationOptions::for_non_combat_with_uniform_odds(vec![CardPoolId::ColorlessCardPool], CardFilter::None),
                "room_shop" => CardCreationOptions::for_room(&g, PlayerId::P0, RoomType::Shop),
                "pool_skills" => CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::RegularEncounter, CardFilter::Type(CardType::Skill)),
                "custom_attacks_forced" => {
                    let attacks: Vec<CardId> = factory::unlocked_cards(pool).into_iter().filter(|c| c.def().ty == CardType::Attack).collect();
                    CardCreationOptions::custom(attacks, CardCreationSource::Other, CardRarityOddsType::EliteEncounter).with_flags(CardCreationFlags::FORCE_RARITY_ODDS_CHANGE)
                }
                "room_elite" => CardCreationOptions::for_room(&g, PlayerId::P0, RoomType::Elite),
                "default_pool_colorless_both" => CardCreationOptions::for_non_combat_with_default_odds(vec![pool, CardPoolId::ColorlessCardPool], CardFilter::None),
                other => panic!("unknown step kind {other}"),
            };
            let mut x = Exec::default();
            let cards = rewards::create_for_reward(&mut Cx::new(&mut g, &mut x), PlayerId::P0, count, &options).expect("no choice");
            let s = step.arr();
            assert_eq!(cards_golden(&cards_t, &s[1..]), cards_of(&g, &cards), "cards: {ctx}");
            assert_eq!(s[0].i(), g.players[0].card_rarity_offset as i64, "card rarity offset after the step (f32 bits): {ctx}");
        }
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {}", c.ctx());
    }
}

fn relic_script(key: &str, ops_key: &str) {
    let gold = rolls();
    let relics_t = table(gold, "relics");
    let ops: Vec<(i64, RelicRarity)> = gold[ops_key].arr().iter().map(|o| (o[0].i(), relic_rarity(o[1].s()))).collect();
    let mut ran = 0;
    for c in &cases(gold) {
        let e = &c.j[key];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let ctx = format!("{} script={key}", c.ctx());
        let mut g = c.fresh();
        let floors = e["floors"].i() as usize;
        if floors > 0 {
            // `RunState.TotalFloor` counts the visited map points; the engine caches it in `Game::total_floor`
            // whenever a map point is entered (`run::enter_map_point`).
            g.run_mut().history.push(vec![MapHistoryEntry { point_type: MapPointType::Monster, rooms: vec![RoomType::Monster] }; floors]);
            g.total_floor = run::total_floor_of(&g);
        }
        let mut got = Vec::new();
        for (kind, rarity) in &ops {
            let relic = match kind {
                0 => relic_bag::pull_next_relic_from_front_rarity(&mut g, PlayerId::P0, *rarity),
                1 => relic_bag::pull_next_relic_from_front(&mut g, PlayerId::P0),
                2 => relic_bag::pull_next_relic_from_back(&mut g, PlayerId::P0, *rarity, &|_, r| r.def().allowed_in_shops),
                _ => {
                    let rarity = relic_bag::roll_relic_rarity_for_player(&mut g, PlayerId::P0);
                    relic_bag::pull_next_relic_from_back(&mut g, PlayerId::P0, rarity, &|_, _| true)
                }
            };
            got.push(relic.slug());
        }
        let exp = names(&relics_t, &e["pulls"]);
        if let Some(i) = (0..exp.len()).find(|i| exp[*i] != got[*i]) {
            panic!("relic pull #{i} (op {:?}): expected {} got {}: {ctx}\n expected {exp:?}\n      got {got:?}", ops[i], exp[i], got[i]);
        }
        assert_eq!(bag_fingerprint_golden(&relics_t, &e["player_bag"]), bag_fingerprint(&g.players[0].relic_bag), "player grab bag after the pulls: {ctx}");
        assert_eq!(bag_fingerprint_golden(&relics_t, &e["shared_bag"]), bag_fingerprint(&g.run().shared_bag), "shared grab bag after the pulls: {ctx}");
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {ctx}");
    }
    assert!(ran > 0);
}

/// `RelicFactory.PullNextRelicFromFront` / `PullNextRelicFromBack` (fixed and rolled rarities, the merchant filter).
#[test]
fn relic_pulls_match_oracle() {
    relic_script("relics", "relic_ops_mixed");
}

/// Draining every rarity: Shop -> Common -> Uncommon -> Rare fallthrough and the Circlet fallback.
#[test]
fn relic_pulls_until_exhausted_match_oracle() {
    relic_script("relics_exhaust", "relic_ops_exhaust");
}

/// The same pulls on floor 41+, where `IsBeforeAct3TreasureChest` relics are no longer allowed.
#[test]
fn relic_pulls_late_in_the_run_match_oracle() {
    relic_script("relics_late", "relic_ops_mixed");
}

/// `PotionFactory`: out of combat (reward and shop rngs), in combat, and with a blacklist.
#[test]
fn potion_rolls_match_oracle() {
    let gold = rolls();
    let potions_t = table(gold, "potions");
    let slugs = |v: &[Option<PotionId>]| v.iter().map(|p| p.map_or("-", |p| p.slug())).collect::<Vec<_>>();
    let mut ran = 0;
    for c in &cases(gold) {
        let ctx = c.ctx();
        let e = &c.j["potions"];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let mut g = c.fresh();
        let got: Vec<Option<PotionId>> =
            (0..30).map(|_| run::with_rng(&mut g, RngSel::Player(PlayerId::P0, PStream::Rewards), |g, r| relic_bag::create_random_potion_out_of_combat(g, PlayerId::P0, r, &[]))).collect();
        assert_eq!(names(&potions_t, &e["rewards"]), slugs(&got), "CreateRandomPotionOutOfCombat (rewards rng): {ctx}");
        for (n, exp) in e["shops"].arr().iter().enumerate() {
            let got = run::with_rng(&mut g, RngSel::Player(PlayerId::P0, PStream::Shops), |g, r| relic_bag::create_random_potions(relic_bag::potion_options(g, PlayerId::P0, &[]), 3, r));
            assert_eq!(names(&potions_t, exp), slugs(&got), "CreateRandomPotionsOutOfCombat(3) #{n} (shops rng): {ctx}");
        }
        let got: Vec<Option<PotionId>> = (0..20)
            .map(|_| run::with_rng(&mut g, RngSel::Run(Stream::CombatPotionGeneration), |g, r| relic_bag::create_random_potion_in_combat(g, PlayerId::P0, r, &[])))
            .collect();
        assert_eq!(names(&potions_t, &e["combat"]), slugs(&got), "CreateRandomPotionInCombat: {ctx}");
        let blacklist: Vec<PotionId> = names(&potions_t, &e["blacklist"]).iter().map(|s| PotionId::from_slug(s).unwrap()).collect();
        let options = relic_bag::potion_options(&g, PlayerId::P0, &[]);
        let every_third: Vec<PotionId> = options.iter().copied().step_by(3).collect();
        assert_eq!(blacklist, every_third, "GetPotionOptions order (every third option): {ctx}");
        let got: Vec<Option<PotionId>> =
            (0..10).map(|_| run::with_rng(&mut g, RngSel::Run(Stream::Niche), |g, r| relic_bag::create_random_potion_out_of_combat(g, PlayerId::P0, r, &blacklist))).collect();
        assert_eq!(names(&potions_t, &e["blacklisted"]), slugs(&got), "CreateRandomPotionOutOfCombat with a blacklist: {ctx}");
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {ctx}");
    }
    assert!(ran > 0);
}

/// Three complete `MerchantInventory.CreateForNormalMerchant` inventories in a row: cards (with the sale slot and
/// upgrade rolls), colorless cards, relics, potions, all prices, and the card removal cost.
#[test]
fn merchant_inventories_match_oracle() {
    let gold = rolls();
    let (cards_t, relics_t, potions_t) = (table(gold, "cards"), table(gold, "relics"), table(gold, "potions"));
    for c in &cases(gold) {
        let e = &c.j["shops"];
        let mut g = c.fresh();
        for (n, exp) in e["shops"].arr().iter().enumerate() {
            let ctx = format!("{} shop #{n}", c.ctx());
            g.act_index = n as i32;
            g.players[0].card_shop_removals_used = n as i32;
            let mut x = Exec::default();
            shop::create_inventory(&mut Cx::new(&mut g, &mut x), PlayerId::P0).expect("no choice");
            let s = g.run().shops[0].clone().expect("shop");
            let card_rows = |row: &[shop::CardEntry]| -> Vec<String> {
                row.iter()
                    .map(|en| {
                        let card = en.card.expect("stocked");
                        format!("{}+{} cost={} sale={}", g.card(card).id.slug(), g.card(card).upgrade, en.cost, en.on_sale as u8)
                    })
                    .collect()
            };
            let card_rows_golden = |v: &J| -> Vec<String> {
                v.arr().iter().map(|en| format!("{}+{} cost={} sale={}", name(&cards_t, en[0].i()), en[1].i(), en[2].i(), en[3].i())).collect()
            };
            assert_eq!(card_rows_golden(&exp["character_cards"]), card_rows(&s.character_cards), "character cards: {ctx}");
            assert_eq!(card_rows_golden(&exp["colorless_cards"]), card_rows(&s.colorless_cards), "colorless cards: {ctx}");
            let relics: Vec<String> = s.relics.iter().map(|(r, cost)| format!("{} cost={cost}", r.expect("stocked").slug())).collect();
            let relics_exp: Vec<String> = exp["relics"].arr().iter().map(|r| format!("{} cost={}", name(&relics_t, r[0].i()), r[1].i())).collect();
            assert_eq!(relics_exp, relics, "relics: {ctx}");
            let potions: Vec<String> = s.potions.iter().map(|(p, cost)| format!("{} cost={cost}", p.expect("stocked").slug())).collect();
            let potions_exp: Vec<String> = exp["potions"].arr().iter().map(|p| format!("{} cost={}", name(&potions_t, p[0].i()), p[1].i())).collect();
            assert_eq!(potions_exp, potions, "potions: {ctx}");
            assert_eq!(exp["removal"].i(), shop::removal_cost(&g, PlayerId::P0) as i64, "card removal cost: {ctx}");
            // The prices agents see go through `MerchantEntry.Cost` (`Hook.ModifyMerchantPrice`): unchanged on a fresh run.
            let listed: Vec<i64> = shop::entries(&g, PlayerId::P0).iter().map(|(_, cost)| *cost as i64).collect();
            let listed_exp: Vec<i64> = ["character_cards", "colorless_cards"]
                .iter()
                .flat_map(|k| exp[*k].arr().iter().map(|en| en[2].i()))
                .chain(exp["relics"].arr().iter().map(|r| r[1].i()))
                .chain(exp["potions"].arr().iter().map(|p| p[1].i()))
                .chain([exp["removal"].i()])
                .collect();
            assert_eq!(listed_exp, listed, "listed prices: {ctx}");
            g.run_mut().shops.clear();
        }
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {}", c.ctx());
    }
}

/// `CardFactory.CreateRandomCardForTransform` (default options and explicit options) with the Transformations rng,
/// for originals of every kind: character cards incl. basics, colorless, curse, status, event, quest and token cards.
#[test]
fn card_transforms_match_oracle() {
    let gold = rolls();
    let cards_t = table(gold, "cards");
    let mut ran = 0;
    for c in &cases(gold) {
        let e = &c.j["transforms"];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let mut g = c.fresh();
        let colorless = factory::unlocked_cards(CardPoolId::ColorlessCardPool);
        for (key, with_options) in [("steps", false), ("with_colorless_options", true)] {
            for (n, step) in e[key].arr().iter().enumerate() {
                let original = CardId::from_slug(name(&cards_t, step[0].i())).unwrap();
                let in_combat = step[1].i() == 1;
                let ctx = format!("{} {key} #{n} original={original:?} in_combat={in_combat}", c.ctx());
                let uid = run::create_card(&mut g, PlayerId::P0, original);
                let result = run::with_rng(&mut g, RngSel::Player(PlayerId::P0, PStream::Transformations), |g, r| {
                    if with_options {
                        factory::create_random_card_for_transform_from(g, uid, &colorless, in_combat, r)
                    } else {
                        factory::create_random_card_for_transform(g, uid, in_combat, r)
                    }
                });
                assert_eq!(name(&cards_t, step[2].i()), g.card(result).id.slug(), "transformed into: {ctx}");
            }
        }
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {}", c.ctx());
    }
    assert!(ran > 0);
}

/// Flat dump of the open shop in the oracle's layout: 7 cards x [card, upgrade, listed cost, on sale], 3 relics x
/// [relic, listed cost], 3 potions x [potion, listed cost], removal cost. Returned as labelled strings for readable diffs.
fn inventory_dump(g: &Game) -> Vec<String> {
    let s = g.run().shops[0].as_ref().expect("shop");
    let listed = shop::entries(g, PlayerId::P0);
    assert_eq!(listed.len(), 14, "every entry should be stocked");
    let mut out = Vec::new();
    for (i, en) in s.character_cards.iter().chain(s.colorless_cards.iter()).enumerate() {
        let card = en.card.expect("stocked");
        out.push(format!("card[{i}]={}", g.card(card).id.slug()));
        out.push(format!("card[{i}].upgrade={}", g.card(card).upgrade));
        out.push(format!("card[{i}].cost={}", listed[i].1));
        out.push(format!("card[{i}].sale={}", en.on_sale as u8));
    }
    for (i, (r, _)) in s.relics.iter().enumerate() {
        out.push(format!("relic[{i}]={}", r.expect("stocked").slug()));
        out.push(format!("relic[{i}].cost={}", listed[7 + i].1));
    }
    for (i, (p, _)) in s.potions.iter().enumerate() {
        out.push(format!("potion[{i}]={}", p.expect("stocked").slug()));
        out.push(format!("potion[{i}].cost={}", listed[10 + i].1));
    }
    out.push(format!("removal.cost={}", listed[13].1));
    out
}
fn inventory_dump_golden(cards_t: &[String], relics_t: &[String], potions_t: &[String], flat: &[i64]) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..7 {
        out.push(format!("card[{i}]={}", name(cards_t, flat[i * 4])));
        out.push(format!("card[{i}].upgrade={}", flat[i * 4 + 1]));
        out.push(format!("card[{i}].cost={}", flat[i * 4 + 2]));
        out.push(format!("card[{i}].sale={}", flat[i * 4 + 3]));
    }
    for i in 0..3 {
        out.push(format!("relic[{i}]={}", name(relics_t, flat[28 + i * 2])));
        out.push(format!("relic[{i}].cost={}", flat[28 + i * 2 + 1]));
    }
    for i in 0..3 {
        out.push(format!("potion[{i}]={}", name(potions_t, flat[34 + i * 2])));
        out.push(format!("potion[{i}].cost={}", flat[34 + i * 2 + 1]));
    }
    out.push(format!("removal.cost={}", flat[40]));
    out
}

/// A merchant with The Courier owned: discounted prices (`Hook.ModifyMerchantPrice`) and restocking of bought
/// entries (`MerchantEntry.OnTryPurchaseWrapper` -> `RestockAfterPurchase`), entry by entry.
fn restock_script(key: &str, script_key: &str) {
    let gold = rolls();
    let (cards_t, relics_t, potions_t) = (table(gold, "cards"), table(gold, "relics"), table(gold, "potions"));
    let script: Vec<(i64, usize)> = gold[script_key].arr().iter().map(|s| (s[0].i(), s[1].i() as usize)).collect();
    let mut ran = 0;
    for c in &cases(gold) {
        let e = &c.j[key];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let mut g = c.fresh();
        sts2::core::api::add_relic_silently(&mut g, PlayerId::P0, RelicId::TheCourier);
        g.act_index = 1;
        let mut x = Exec::default();
        shop::create_inventory(&mut Cx::new(&mut g, &mut x), PlayerId::P0).expect("no choice");
        let dumps = e["dumps"].arr();
        let mut exp: Vec<i64> = dumps[0].ints();
        assert_eq!(inventory_dump_golden(&cards_t, &relics_t, &potions_t, &exp), inventory_dump(&g), "initial inventory: {}", c.ctx());
        for (n, ((row, slot), diff)) in script.iter().zip(&dumps[1..]).enumerate() {
            let ctx = format!("{} purchase #{n} row={row} slot={slot}", c.ctx());
            for d in diff.arr().chunks(2) {
                exp[d[0].i() as usize] = d[1].i();
            }
            let listed = shop::entries(&g, PlayerId::P0);
            let index = match row {
                0 => *slot,
                1 => 5 + slot,
                _ => 10 + slot,
            };
            let (info, cost) = listed[index];
            // The belt never fills up (the oracle's `PotionCmd.TryToProcure` always succeeds).
            for p in g.players[0].potions.iter_mut() {
                *p = None;
            }
            let mut x = Exec::default();
            let ok = shop::purchase_listed(&mut Cx::new(&mut g, &mut x), PlayerId::P0, info, cost, Some(index), true, true).expect("no choice");
            assert!(ok, "purchase failed: {ctx}");
            assert_eq!(inventory_dump_golden(&cards_t, &relics_t, &potions_t, &exp), inventory_dump(&g), "inventory after the purchase: {ctx}");
        }
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {}", c.ctx());
    }
    assert!(ran > 0);
}

// DIVERGENCE (found by the oracle; `sts2-core` not changed):
//   C#:   Entities.Merchant/MerchantEntry.cs `OnTryPurchaseWrapper` calls `RestockAfterPurchase(inventory)` INSTEAD OF
//         `ClearAfterPurchase()`, and MerchantCardEntry.cs `RestockAfterPurchase` is `IsOnSale = false; Populate();`.
//         So when `Populate()` builds its exclusion set (`_inventory.CardEntries.Select(e => e.CreationResult?.Card.CanonicalInstance)`)
//         the entry still holds the card that was just bought: the bought card cannot be restocked into its own slot.
//   Rust: `run::shop::purchase` (Card branch) sets `e.card = None` before `populate_card_entry`, so the bought card
//         stays in the candidate pool; whenever it has the rolled rarity (and type) the `NextItem` pick shifts.
//   First difference: seed=ABCDEFGHJK Ironclad A0, purchase #0 (character slot 0, BREAKTHROUGH bought):
//         expected restock SETUP_STRIKE, got POMMEL_STRIKE. Rng consumption is the same (Rewards +2 / Shops +2 per
//         character-card restock), only the pool differs.
#[test]
fn merchant_card_restock_with_the_courier_matches_oracle() {
    restock_script("shop_restock_cards", "restock_cards_script");
}

// DIVERGENCE (found by the oracle; `sts2-core` not changed):
//   C#:   Entities.Merchant/MerchantPotionEntry.cs `RestockAfterPurchase` is just `FillSlot(Array.Empty<PotionModel>())`,
//         and `FillSlot` is `Model = PotionFactory.CreateRandomPotionOutOfCombat(...).ToMutable(); CalcCost(); MarkPotionAsSeen`:
//         ONE `CalcCost()`, i.e. 3 draws from the Shops rng per restock (rarity float, NextItem, price float).
//   Rust: `run::shop::purchase` (Potion branch) calls `potion_cost` twice ("FillSlot ends in CalcCost() and
//         RestockAfterPurchase calls it again"): 4 Shops draws per restock, and the listed price is the second roll.
//   Evidence: Shops counter after one restock is 28 -> 32 in Rust; the oracle goes 28 -> 49 over the 7 restocks of the
//         script (3 each). First visible difference: seed=ABCDEFGHJK Ironclad A0, purchase #1 (potion slot 2):
//         expected COLORLESS_POTION cost=40, got LIQUID_BRONZE cost=57 (purchase #0 only matches because both price
//         rolls round to 40).
//   Also visible in the expected data: the original can restock a potion that another slot already holds (no
//         blacklist). `ShopEntryInfo::Potion(id)` identifies the entry by potion id, so buying the second of two equal
//         potions would restock the first slot in Rust; this cannot be exercised until the draw count is fixed.
#[test]
fn merchant_potion_restock_with_the_courier_matches_oracle() {
    restock_script("shop_restock_potions", "restock_potions_script");
}

/// Treasure room relics (`TreasureRoomRelicSynchronizer.BeginRelicPicking`): rarity from the TreasureRoomRelics rng,
/// pulled from the front of the SHARED grab bag, which refills an emptied rarity (`refreshAllowed`).
#[test]
fn treasure_relic_pulls_match_oracle() {
    let gold = rolls();
    let relics_t = table(gold, "relics");
    let mut ran = 0;
    for c in &cases(gold) {
        let e = &c.j["treasure"];
        if e.is_null() {
            continue;
        }
        ran += 1;
        let ctx = c.ctx();
        let mut g = c.fresh();
        let mut got = Vec::new();
        for i in 0..e["pulls"].arr().len() {
            let rarity = if i < 70 { relic_bag::roll_relic_rarity(g.rng(Stream::TreasureRoomRelics)) } else { RelicRarity::Common };
            let relic = relic_bag::pull_from_front(&mut g, relic_bag::Bag::Shared, rarity, &|_, _| true).unwrap_or(RelicId::Circlet);
            got.push(relic.slug());
        }
        let exp = names(&relics_t, &e["pulls"]);
        if let Some(i) = (0..exp.len()).find(|i| exp[*i] != got[*i]) {
            panic!("treasure relic pull #{i}: expected {} got {}: {ctx}\n expected {exp:?}\n      got {got:?}", exp[i], got[i]);
        }
        assert_eq!(bag_fingerprint_golden(&relics_t, &e["shared_bag"]), bag_fingerprint(&g.run().shared_bag), "shared grab bag after the pulls: {ctx}");
        assert_eq!(bag_fingerprint_golden(&relics_t, &e["player_bag"]), bag_fingerprint(&g.players[0].relic_bag), "player grab bag after the pulls: {ctx}");
        assert_eq!(e["counters"].ints(), counters(&g), "rng counters: {ctx}");
    }
    assert!(ran > 0);
}

/// The Rng an event gets, `new Rng(player, eventId)`: `(uint)((int)runSeed + playerSlot + hash(Id.Entry))`.
#[test]
fn event_rngs_match_oracle() {
    let g = setup();
    let events = table(g, "events");
    for e in g["event_rngs"].arr() {
        let seed = e["seed"].s();
        let game = fresh(seed, CharacterId::Ironclad, 0);
        for (slug, exp) in events.iter().zip(e["rngs"].arr()) {
            let id = EventId::from_slug(slug).unwrap_or_else(|| panic!("unknown event {slug}"));
            let s = run::event_seed(&game, PlayerId::P0, id);
            assert_eq!(exp[0].i(), s as i64, "event rng seed: seed={seed} event={slug}");
            assert_eq!(exp[1].i(), sts2::core::dotnet::Rng::new(s).next_int(1_000_000) as i64, "first roll: seed={seed} event={slug}");
        }
    }
}

/// In-combat card generation (`CardFactory.GetDistinctForCombat` / `GetForCombat`) on the CombatCardGeneration rng.
/// Run in a sandbox combat, which must not have touched that rng before the script starts.
#[test]
fn combat_card_generation_matches_oracle() {
    use sts2::core::api::{SandboxCombat, SandboxSpec, Sim};
    let gold = rolls();
    let cards_t = table(gold, "cards");
    let mut ran = 0;
    for c in &cases(gold) {
        let e = &c.j["combat_cards"];
        if e.is_null() {
            continue;
        }
        ran += 1;
        sts2::init();
        let mut sim = Sim::sandbox(&SandboxSpec::new(c.seed, c.ch));
        sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
        assert_eq!(0, sim.g.rngs[Stream::CombatCardGeneration as usize].counter(), "the combat start used the card generation rng: {}", c.ctx());
        let own = factory::unlocked_cards(c.ch.def().card_pool.unwrap());
        let colorless = factory::unlocked_cards(CardPoolId::ColorlessCardPool);
        let of_type = |ty: CardType| own.iter().copied().filter(|c| c.def().ty == ty).collect::<Vec<CardId>>();
        for (n, step) in e["steps"].arr().iter().enumerate() {
            let (kind, count) = (step[0].i(), step[1].i() as usize);
            let ctx = format!("{} step #{n} kind={kind} count={count}", c.ctx());
            let pool: Vec<CardId> = match kind {
                0 | 5 => own.clone(),
                1 => of_type(CardType::Attack),
                2 => of_type(CardType::Skill),
                3 => of_type(CardType::Power),
                _ => colorless.clone(),
            };
            let got: Vec<&str> = sim.with_cx(|cx| {
                let uids = if kind < 5 {
                    factory::get_distinct_for_combat(cx.g, PlayerId::P0, &pool, count, Stream::CombatCardGeneration)
                } else {
                    factory::get_for_combat(cx.g, PlayerId::P0, &pool, count, Stream::CombatCardGeneration)
                };
                Ok(uids.iter().map(|u| cx.card(*u).id.slug()).collect())
            });
            let exp: Vec<&str> = step.arr()[2..].iter().map(|i| name(&cards_t, i.i())).collect();
            assert_eq!(exp, got, "generated cards: {ctx}");
        }
        assert_eq!(e["counters"][3].i(), sim.g.rngs[Stream::CombatCardGeneration as usize].counter() as i64, "CombatCardGeneration counter: {}", c.ctx());
    }
    assert!(ran > 0);
}

// DIVERGENCE (found by reading the original while writing the oracle's room script; `sts2-core` not changed, and not
// golden-driven because RewardsSet itself is UI-bound and is not compiled into the oracle):
//   C#:   Rewards/RewardsSet.cs `WithRewardsFromRoom`:
//             Room = room;
//             if (room.RoomType == RoomType.Boss && Player.RunState.CurrentActIndex >= Player.RunState.Acts.Count - 1)
//             {
//                 return this;
//             }
//             ... Rewards.AddRange(GenerateRewardsFor(Player, room));
//             if (Room is CombatRoom combatRoom && combatRoom.ExtraRewards.TryGetValue(Player, out List<Reward> value))
//                 Rewards.AddRange(value);
//         The early return for a boss of the last act also skips `CombatRoom.ExtraRewards`.
//   Rust: `run::rewards::offer_for_combat_room_end` skips only `generate_rewards_for_combat` for that room and still does
//         `rewards.extend(extra)`, so rewards queued with `run::add_extra_reward` during a final-act boss fight are
//         populated (consuming the Rewards rng) and offered.
//   Expected: an empty rewards set (nothing to choose). Actual: the extra reward is offered.
#[test]
fn last_act_boss_room_offers_no_rewards_at_all() {
    let mut g = fresh("ABCDEFGHJK", CharacterId::Ironclad, 0);
    g.act_index = g.run().acts.len() as i32 - 1;
    let before = counters(&g);
    let room = RoomInfo { room_type: RoomType::Boss, encounter: None, is_combat: true };
    let mut x = Exec::default();
    let r = rewards::offer_for_combat_room_end(&mut Cx::new(&mut g, &mut x), PlayerId::P0, &room, true, 1.0, vec![Reward::gold_range(10, 20), Reward::random_potion()]);
    assert!(r.is_ok(), "nothing should be offered, but a rewards choice was raised: {:?}", g.run().offered_rewards);
    assert_eq!(before, counters(&g), "no reward may be populated");
}
