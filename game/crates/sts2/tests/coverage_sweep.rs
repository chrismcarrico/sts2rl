//! Directed coverage sweep: every content class is exercised by the fuzz batch, by a directed
//! scenario in this file, or is listed in `EXCEPTIONS` with a checked reason.
//!
//! `cargo test -p sts2 --features coverage --test coverage_sweep`
//!
//! The coverage counters are process-global, so the whole file is ONE `#[test]`: it runs every
//! scenario as a plain function (each must move the counter of every class it claims and asserts
//! at least one effect taken from the embedded C#), then checks completeness:
//!
//! * every class is in `tests/data/coverage_fuzz_baseline.txt` (what a 3,000-run fuzz batch
//!   exercised, written by the `fuzz` example with `COVERAGE_WRITE_BASELINE=1`), or was exercised
//!   by a scenario here, or is in `EXCEPTIONS`;
//! * no `EXCEPTIONS` entry was exercised (by a scenario or by the recorded batch): a stale entry fails;
//! * every baseline line and every name in this file is a class that still exists.
//!
//! A recorded baseline was chosen over a built-in fuzz batch because a batch large enough to reach
//! the rare classes takes minutes in the test profile. It cannot go stale silently in the direction
//! that matters here: a class added later is in neither list and fails this test, and a renamed or
//! removed class fails the name check. The other direction (a class the recorded batch reached but
//! a later batch no longer does) is reported by the `fuzz` example itself, which compares its batch
//! with the baseline whenever it is run with `--features coverage`.
#![cfg(feature = "coverage")]

mod common;
use common::*;
use sts2::core::coverage::{self, Kind};
use sts2::core::exec::ChoiceItem;
use sts2::core::map::MapPointType;
use sts2::core::prelude::{card, combat, hook, vars, CardCmd, CardFactory, CardPileCmd, CreatureCmd, Dec, RelicCmd, RestOption};
use sts2::core::run::{self, relic_bag};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

type Class = (Kind, &'static str);

struct Scenario {
    name: &'static str,
    covers: &'static [Class],
    run: fn(),
}

macro_rules! scenarios {
    ($($f:ident => [$($kind:ident $class:ident),* $(,)?];)*) => {
        const SCENARIOS: &[Scenario] = &[$(Scenario { name: stringify!($f), covers: &[$((Kind::$kind, stringify!($class))),*], run: $f }),*];
    };
}

scenarios! {
    // ---- playable cards (and the powers only they apply)
    corruption => [Card Corruption, Power CorruptionPower];
    clash => [Card Clash];
    alchemize => [Card Alchemize];
    feeding_frenzy => [Card FeedingFrenzy, Power FeedingFrenzyPower];
    hand_of_greed => [Card HandOfGreed];
    rip_and_tear => [Card RipAndTear];
    // ---- cards that cannot be played: drawn, and their effect checked
    keyword_only_curses_and_statuses => [Card AscendersBane, Card Clumsy, Card Dazed, Card Folly, Card CurseOfTheBell, Card Greed, Card Injury, Card Soot, Card Wound, Card PoorSleep, Card Writhe];
    turn_end_curses_and_statuses => [Card BadLuck, Card Burn, Card Decay, Card Infection, Card Wither, Card Debt, Card Doubt, Card Shame, Card Regret];
    normality => [Card Normality];
    void_card => [Card Void];
    guilty => [Card Guilty];
    byrdonis_egg => [Card ByrdonisEgg];
    lantern_key => [Card LanternKey];
    spoils_map => [Card SpoilsMap];
    knowledge_demon_choices => [Card Disintegration, Card MindRot, Card Sloth, Card WasteAway];
    // ---- relics
    big_hat => [Relic BigHat];
    emotion_chip => [Relic EmotionChip];
    helical_dart => [Relic HelicalDart, Power HelicalDartPower];
    mini_regent => [Relic MiniRegent];
    miniature_tent => [Relic MiniatureTent];
    orange_dough => [Relic OrangeDough];
    philosophers_stone => [Relic PhilosophersStone];
    power_cell => [Relic PowerCell];
    punch_dagger => [Relic PunchDagger, Enchantment Momentum];
    regalite => [Relic Regalite];
    ring_of_the_drake => [Relic RingOfTheDrake];
    ruined_helmet => [Relic RuinedHelmet];
    undying_sigil => [Relic UndyingSigil];
    vitruvian_minion => [Relic VitruvianMinion];
    ivory_tile => [Relic IvoryTile];
    ninja_scroll => [Relic NinjaScroll];
    prismatic_gem => [Relic PrismaticGem];
    the_abacus => [Relic TheAbacus];
    velvet_choker => [Relic VelvetChoker];
    circlet => [Relic Circlet];
    byrdpip => [Relic Byrdpip, Monster Byrdpip];
    paels_legion => [Relic PaelsLegion, Monster PaelsLegion];
    // ---- potions
    bone_brew => [Potion BoneBrew, Monster Osty];
    pot_of_ghouls => [Potion PotOfGhouls];
    cosmic_concoction => [Potion CosmicConcoction];
    kings_courage => [Potion KingsCourage];
    essence_of_darkness => [Potion EssenceOfDarkness];
    potion_of_capacity => [Potion PotionOfCapacity];
    ghost_in_a_jar => [Potion GhostInAJar];
    soldiers_stew => [Potion SoldiersStew];
    fairy_in_a_bottle => [Potion FairyInABottle];
    ashwater => [Potion Ashwater];
    glowwater_potion => [Potion GlowwaterPotion];
    // ---- enchantments
    momentum => [Enchantment Momentum];
    vigorous => [Enchantment Vigorous];
    // ---- monsters, encounters, events
    test_monsters => [Monster BigDummy, Monster OneHpMonster, Monster TenHpMonster, Monster SingleAttackMoveMonster, Monster MultiAttackMoveMonster];
    tunneler_normal => [Encounter TunnelerNormal];
    architect_encounter => [Monster Architect, Encounter TheArchitectEventEncounter];
    the_architect_event => [Encounter TheArchitectEventEncounter, Event TheArchitect];
    fake_merchant_fight => [Event FakeMerchant, Encounter FakeMerchantEventEncounter, Monster FakeMerchantMonster, Relic FakeMerchantsRug];
    the_future_of_potions => [Event TheFutureOfPotions];
}

// ------------------------------------------------------------------ exceptions

/// Why a class is allowed to be exercised by nothing.
#[derive(Clone, Copy, Debug)]
enum Why {
    /// The card's `MultiplayerConstraint` is `MultiplayerOnly` (generated card table, from the C#
    /// constructor): it is filtered out of every pool and reward of a one-player run.
    /// Checked here against `CardDef::mp`.
    MultiplayerOnlyCard,
    /// A power that only the named multiplayer-only cards apply, directly or through the named
    /// power (C#: the only `PowerCmd.Apply<T>` of it is in those classes). Checked here: the named
    /// cards are `MultiplayerOnly`, and no other content source mentions the power.
    OnlyFromMultiplayerCards(&'static [&'static str]),
    /// `IsAllowed(runState) => runState.Players.Count > 1`. Checked here against the ported `is_allowed`.
    MultiplayerOnlyRelic,
    /// No card, relic, power, monster, encounter or event of the game refers to the class: in the
    /// C# only `AbstractModelSubtypes.cs` (the model registry) names it (and, for an enchantment,
    /// the dev console's `enchant` command, which takes any id). Checked here: no ported source
    /// outside the class's own file mentions it.
    NothingRefersToIt,
    /// Needs cross-run profile data, which the scoped game does not have.
    NeedsProfile,
}

const EXCEPTIONS: &[(Kind, &str, Why)] = &[
    // The 21 cards of `CardDef::mp == MultiplayerOnly` (they target or need another player).
    (Kind::Card, "BeaconOfHope", Why::MultiplayerOnlyCard),
    (Kind::Card, "BelieveInYou", Why::MultiplayerOnlyCard),
    (Kind::Card, "Coordinate", Why::MultiplayerOnlyCard),
    (Kind::Card, "DemonicShield", Why::MultiplayerOnlyCard),
    (Kind::Card, "EnergySurge", Why::MultiplayerOnlyCard),
    (Kind::Card, "Flanking", Why::MultiplayerOnlyCard),
    (Kind::Card, "GangUp", Why::MultiplayerOnlyCard),
    (Kind::Card, "GlimpseBeyond", Why::MultiplayerOnlyCard),
    (Kind::Card, "HammerTime", Why::MultiplayerOnlyCard),
    (Kind::Card, "HuddleUp", Why::MultiplayerOnlyCard),
    (Kind::Card, "Ignition", Why::MultiplayerOnlyCard),
    (Kind::Card, "Intercept", Why::MultiplayerOnlyCard),
    (Kind::Card, "Knockdown", Why::MultiplayerOnlyCard),
    (Kind::Card, "Largesse", Why::MultiplayerOnlyCard),
    (Kind::Card, "LegionOfBone", Why::MultiplayerOnlyCard),
    (Kind::Card, "Lift", Why::MultiplayerOnlyCard),
    (Kind::Card, "Mimic", Why::MultiplayerOnlyCard),
    (Kind::Card, "Rally", Why::MultiplayerOnlyCard),
    (Kind::Card, "Sneaky", Why::MultiplayerOnlyCard),
    (Kind::Card, "TagTeam", Why::MultiplayerOnlyCard),
    (Kind::Card, "Tank", Why::MultiplayerOnlyCard),
    // Powers applied only by those cards. C#: `grep -rlw <Power> .reference/src` finds only the
    // card (or the intermediate power) named here, besides the power itself and the registry.
    (Kind::Power, "BeaconOfHopePower", Why::OnlyFromMultiplayerCards(&["BeaconOfHope"])),
    (Kind::Power, "CoordinatePower", Why::OnlyFromMultiplayerCards(&["Coordinate"])),
    (Kind::Power, "CoveredPower", Why::OnlyFromMultiplayerCards(&["Intercept"])),
    (Kind::Power, "InterceptPower", Why::OnlyFromMultiplayerCards(&["Intercept", "CoveredPower"])),
    (Kind::Power, "FlankingPower", Why::OnlyFromMultiplayerCards(&["Flanking"])),
    (Kind::Power, "HammerTimePower", Why::OnlyFromMultiplayerCards(&["HammerTime"])),
    (Kind::Power, "KnockdownPower", Why::OnlyFromMultiplayerCards(&["Knockdown"])),
    (Kind::Power, "SneakyPower", Why::OnlyFromMultiplayerCards(&["Sneaky"])),
    (Kind::Power, "TagTeamPower", Why::OnlyFromMultiplayerCards(&["TagTeam"])),
    (Kind::Power, "TankPower", Why::OnlyFromMultiplayerCards(&["Tank"])),
    (Kind::Power, "GuardedPower", Why::OnlyFromMultiplayerCards(&["Tank", "TankPower"])),
    // Classes the shipped game never instantiates.
    (Kind::Power, "GravityPower", Why::NothingRefersToIt),
    (Kind::Power, "LeadershipPower", Why::NothingRefersToIt),
    (Kind::Power, "MagicBombPower", Why::NothingRefersToIt),
    (Kind::Enchantment, "SlumberingEssence", Why::NothingRefersToIt),
    (Kind::Monster, "TheAdversaryMkOne", Why::NothingRefersToIt),
    (Kind::Monster, "TheAdversaryMkTwo", Why::NothingRefersToIt),
    (Kind::Monster, "TheAdversaryMkThree", Why::NothingRefersToIt),
    // `MassiveScroll.IsAllowed`: `runState.Players.Count > 1` (Neow offers it only in multiplayer).
    (Kind::Relic, "MassiveScroll", Why::MultiplayerOnlyRelic),
    // `WelcomeToWongos.CheckObtainWongoBadge`: obtained when `SaveManager.Instance.Progress.WongoPoints % 2000`
    // plus the points of this purchase (at most 32) reaches 2000. Progress is profile data; the port
    // starts every run from an empty profile (`progress_wongo_points() == 0`), so it is never given.
    (Kind::Relic, "WongoCustomerAppreciationBadge", Why::NeedsProfile),
];

// ------------------------------------------------------------------ the test

fn class_index(kind: Kind, name: &str) -> Option<usize> {
    coverage::all_classes().into_iter().find(|(k, n, _)| *k == kind && *n == name).map(|(_, _, i)| i)
}

fn count_of(c: Class) -> u32 {
    let i = class_index(c.0, c.1).unwrap_or_else(|| panic!("no {} class named {}", c.0.label(), c.1));
    coverage::count(c.0, i)
}

fn workspace_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Ported sources (content crates and the engine, without the generated tables and registries)
/// that mention `Enum::Name`, other than `own_file` (the class's own file).
fn mentions(token: &str, own_file: &str) -> Vec<String> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "gen") {
                    walk(&p, out);
                }
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    for e in std::fs::read_dir(workspace_root().join("crates")).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name == "sts2-core" || name.starts_with("sts2-content-") {
            walk(&e.path().join("src"), &mut files);
        }
    }
    assert!(files.len() > 1000, "content sources not found");
    let mut out = Vec::new();
    for f in files {
        let fname = f.file_name().unwrap().to_string_lossy().into_owned();
        // `lib.rs` is the generated registration list; `view.rs` only builds display text.
        if fname == own_file || fname == "lib.rs" || fname == "view.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&f).unwrap();
        // Code lines only: the embedded C# is in `//` comments.
        if text.lines().any(|l| !l.trim_start().starts_with("//") && contains_token(l, token)) {
            out.push(f.display().to_string());
        }
    }
    out
}

fn contains_token(line: &str, token: &str) -> bool {
    line.match_indices(token).any(|(i, _)| !line[i + token.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

fn snake(name: &str) -> String {
    let mut s = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            s.push('_');
        }
        s.extend(c.to_lowercase());
    }
    s
}

fn enum_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Card => "CardId",
        Kind::Power => "PowerId",
        Kind::Relic => "RelicId",
        Kind::Potion => "PotionId",
        Kind::Orb => "OrbId",
        Kind::Enchantment => "EnchantmentId",
        Kind::Affliction => "AfflictionId",
        Kind::Monster => "MonsterId",
        Kind::Encounter => "EncounterId",
        Kind::Event => "EventId",
    }
}

fn card_named(name: &str) -> CardId {
    *CardId::ALL.iter().find(|c| c.name() == name).unwrap_or_else(|| panic!("no card {name}"))
}

/// Checks an exception's reason against the generated tables and the ported sources.
fn check_exception(kind: Kind, name: &str, why: Why) -> Result<(), String> {
    let token = format!("{}::{name}", enum_of(kind));
    let own = format!("{}.rs", snake(name));
    let is_mp = |card: &str| card_named(card).def().mp == MpConstraint::MultiplayerOnly;
    match why {
        Why::MultiplayerOnlyCard => {
            if kind != Kind::Card || !is_mp(name) {
                return Err(format!("{name} is not a MultiplayerOnly card"));
            }
        }
        Why::OnlyFromMultiplayerCards(sources) => {
            let cards: Vec<&str> = sources.iter().copied().filter(|s| !s.ends_with("Power")).collect();
            if cards.is_empty() || !cards.iter().all(|c| is_mp(c)) {
                return Err(format!("{name}: {cards:?} are not all MultiplayerOnly cards"));
            }
            let allowed: Vec<String> = sources.iter().map(|s| format!("{}.rs", snake(s))).collect();
            let others: Vec<String> = mentions(&token, &own).into_iter().filter(|f| !allowed.iter().any(|a| f.ends_with(&format!("/{a}")))).collect();
            if !others.is_empty() {
                return Err(format!("{name} is also mentioned by {others:?}"));
            }
        }
        Why::MultiplayerOnlyRelic => {
            let id = *RelicId::ALL.iter().find(|r| r.name() == name).ok_or("no such relic")?;
            let sim = game("EXC", CharacterId::Ironclad, &[(STRIKE, 0)], &[]);
            if sts2::core::registry::relic_b(id).is_allowed(&sim.g) {
                return Err(format!("{name} is allowed in a one-player run"));
            }
        }
        Why::NothingRefersToIt => {
            let others = mentions(&token, &own);
            if !others.is_empty() {
                return Err(format!("{name} is mentioned by {others:?}"));
            }
        }
        Why::NeedsProfile => {}
    }
    Ok(())
}

#[test]
fn every_class_is_exercised_or_excepted() {
    sts2::init();
    let mut failures: Vec<String> = Vec::new();

    // 1. The directed scenarios. Each runs its class's behaviour and must move its counters.
    for s in SCENARIOS {
        let before: Vec<u32> = s.covers.iter().map(|c| count_of(*c)).collect();
        if let Err(e) = std::panic::catch_unwind(s.run) {
            let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|m| m.to_string())).unwrap_or_default();
            failures.push(format!("scenario {} failed: {msg}", s.name));
            continue;
        }
        for (c, b) in s.covers.iter().zip(before) {
            if count_of(*c) <= b {
                failures.push(format!("scenario {} did not exercise {} {}", s.name, c.0.label(), c.1));
            }
        }
    }

    // 2. The recorded fuzz batch.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/coverage_fuzz_baseline.txt");
    let text = std::fs::read_to_string(path).expect("tests/data/coverage_fuzz_baseline.txt");
    let all = coverage::all_classes();
    let mut by_fuzz = vec![false; all.len()];
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        match all.iter().position(|(k, n, _)| line.strip_prefix(k.label()).and_then(|r| r.strip_prefix(' ')) == Some(n)) {
            Some(i) => by_fuzz[i] = true,
            None => failures.push(format!("baseline line `{line}` names no class (renamed or removed?): re-record the baseline")),
        }
    }

    // 3. Completeness, and no stale exception.
    for (kind, name, why) in EXCEPTIONS {
        if class_index(*kind, name).is_none() {
            failures.push(format!("exception {} {name} names no class", kind.label()));
            continue;
        }
        if let Err(e) = check_exception(*kind, name, *why) {
            failures.push(format!("exception {} {name} ({why:?}) does not hold: {e}", kind.label()));
        }
    }
    let mut missing: Vec<String> = Vec::new();
    let (mut directed, mut fuzz_only) = (0, 0);
    for (i, (kind, name, idx)) in all.iter().enumerate() {
        let here = coverage::count(*kind, *idx) > 0;
        let excepted = EXCEPTIONS.iter().any(|(k, n, _)| k == kind && n == name);
        if excepted && (here || by_fuzz[i]) {
            failures.push(format!(
                "stale exception: {} {name} was exercised by {}",
                kind.label(),
                if here { "this sweep" } else { "the recorded fuzz batch" }
            ));
        }
        if !excepted && !here && !by_fuzz[i] {
            missing.push(format!("{} {name}", kind.label()));
        }
        directed += (here && !by_fuzz[i]) as usize;
        fuzz_only += (!here && by_fuzz[i]) as usize;
    }
    if !missing.is_empty() {
        failures.push(format!("{} classes are neither exercised nor excepted: {}", missing.len(), missing.join(", ")));
    }
    println!(
        "{} classes: {} scenarios; {directed} classes exercised only by this sweep, {fuzz_only} only by the recorded fuzz batch, {} exceptions",
        all.len(),
        SCENARIOS.len(),
        EXCEPTIONS.len()
    );
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

// ------------------------------------------------------------------ helpers

fn sandbox(ch: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId], potions: &[PotionId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("SWEEP", ch);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(relics.to_vec());
    spec.potions = potions.to_vec();
    Sim::sandbox(&spec)
}

/// A fight with 20 energy on turn 1.
fn start(ch: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId], potions: &[PotionId], monsters: &[MonsterId]) -> Sim {
    let mut s = sandbox(ch, deck, relics, potions);
    fight(&mut s, monsters);
    set_energy(&mut s, 20);
    s
}

fn ironclad(deck: &[(CardId, u8)], relics: &[RelicId]) -> Sim {
    start(CharacterId::Ironclad, deck, relics, &[], &[DUMMY])
}

/// `c` plus four Defends in hand against one Big Dummy.
fn solo(c: CardId) -> Sim {
    ironclad(&[(c, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[])
}

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

fn set_energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().energy = n;
        Ok(())
    });
}

fn energy(sim: &Sim) -> i32 {
    sim.g.combat().energy
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
}

fn find(sim: &Sim, pile: PileType, id: CardId) -> CardUid {
    sim.g.combat().pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

/// Plays the first copy of `id`, at the first enemy if it needs a target.
fn go(sim: &mut Sim, id: CardId) {
    let u = find(sim, PileType::Hand, id);
    let t = if card::target_type(&sim.g, u) == TargetType::AnyEnemy { Some(e0(sim)) } else { None };
    play(sim, id, t);
}

fn playable(sim: &Sim, id: CardId) -> bool {
    card::can_play(&sim.g, find(sim, PileType::Hand, id))
}

/// Generates a card into the hand through the normal command (hooks included).
fn give(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, id);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

/// Puts a fresh card on top of a pile without the "generated" hooks.
fn put(sim: &mut Sim, id: CardId, pile: PileType) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, id);
        CardPileCmd::add(cx, c, pile, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn gain_block(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(n), ValueProp::UNPOWERED, None).map(|_| ()));
}

/// HP the first enemy loses while `f` runs.
fn dealt(sim: &mut Sim, f: impl FnOnce(&mut Sim)) -> i32 {
    let e = e0(sim);
    let before = hp(sim, e);
    f(sim);
    before - hp(sim, e)
}

/// HP the player loses over one end of turn.
fn turn_loss(sim: &mut Sim) -> i32 {
    let h = player_hp(sim);
    end_turns(sim, 1);
    h - player_hp(sim)
}

fn drink(sim: &mut Sim) {
    sim.step(Action::UsePotion { slot: 0, target: Some(P) });
}

fn with_potion(ch: CharacterId, potion: PotionId, deck: &[(CardId, u8)]) -> Sim {
    start(ch, deck, &[], &[potion], &[DUMMY])
}

/// A new run advanced past Neow to the map, with relics and potions removed.
fn at_map(seed: &str, ch: CharacterId) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, ch, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim.g.player.relics.clear();
    for p in sim.g.player.potions.iter_mut() {
        *p = None;
    }
    sim
}

/// Turns every reachable map point into `ty` and travels to the first one.
fn travel(sim: &mut Sim, ty: MapPointType) {
    assert_eq!(sim.context(), Context::Map);
    let coords = run::travelable_coords(&sim.g);
    let m = sim.g.run_mut().map.as_mut().expect("map");
    for c in &coords {
        let p = m.get_point(c.col, c.row).expect("point");
        m.points[p as usize].ty = ty;
    }
    let c = coords[0];
    sim.step(Action::Travel { col: c.col as i8, row: c.row as i8 });
}

fn items(sim: &Sim) -> Vec<ChoiceItem> {
    sim.pending_choice().expect("a pending choice").0.items.clone()
}

fn select_where(sim: &mut Sim, f: impl Fn(&ChoiceItem) -> bool) {
    let idx = items(sim).iter().position(f).expect("no such choice item") as u16;
    sim.step(Action::Select { idx });
}

fn sel(sim: &mut Sim, idx: u16) {
    sim.step(Action::Select { idx });
}

fn option_keys(sim: &Sim) -> Vec<String> {
    items(sim)
        .into_iter()
        .map(|i| match i {
            ChoiceItem::EventOption { key, .. } => key,
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

/// Replaces the deck with `cards`.
fn set_deck(sim: &mut Sim, cards: &[CardId]) {
    let old = sim.g.player.deck.clone();
    sim.with_cx(|cx| CardPileCmd::remove_from_deck(cx, &old));
    for &id in cards {
        run::add_starting_card(&mut sim.g, id);
    }
}

fn deck_count(sim: &Sim, id: CardId) -> usize {
    sim.g.player.deck.iter().filter(|c| sim.g.card(**c).id == id).count()
}

/// Kills every enemy with attacks (their HP is forced to 1 first).
fn win_fight(sim: &mut Sim) {
    let mut guard = 0;
    while sim.context() == Context::CombatPlay {
        for e in sim.g.combat().enemies.clone() {
            if sim.g.is_alive(e) {
                sim.g.creatures[e.0 as usize].hp = 1;
                sim.g.creatures[e.0 as usize].block = 0;
            }
        }
        let attack = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::PlayCard { target: Some(_), .. }));
        sim.step(attack.unwrap_or(Action::EndTurn));
        guard += 1;
        assert!(guard < 200);
    }
}

// ------------------------------------------------------------------ playable cards

/// `Corruption`: 3 energy, `CorruptionPower` 1. `CorruptionPower`: Skills cost 0
/// (`TryModifyEnergyCostInCombatLate`) and go to the exhaust pile (`ModifyCardPlayResultPileTypeAndPosition`).
fn corruption() {
    let mut s = ironclad(&[(CardId::Corruption, 0), (DEF, 0), (DEF, 0), (STRIKE, 0), (STRIKE, 0)], &[]);
    let (d, st) = (find(&s, PileType::Hand, DEF), find(&s, PileType::Hand, STRIKE));
    assert_eq!((card::cost(&s.g, d), card::cost(&s.g, st)), (1, 1));
    go(&mut s, CardId::Corruption);
    assert_eq!(energy(&s), 17);
    assert_eq!(power(&s, P, PowerId::CorruptionPower), 1);
    assert_eq!((card::cost(&s.g, d), card::cost(&s.g, st)), (0, 1), "only Skills are free");
    go(&mut s, DEF);
    assert_eq!((energy(&s), block(&s, P)), (17, 5));
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![DEF]);
    go(&mut s, STRIKE);
    assert_eq!(energy(&s), 16);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![STRIKE], "an Attack is discarded as usual");
}

/// `Clash`: 0 energy, 14 damage; `IsPlayable` only while every card in hand is an Attack.
fn clash() {
    let s = ironclad(&[(CardId::Clash, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[]);
    assert!(!playable(&s, CardId::Clash));
    let mut s = ironclad(&[(CardId::Clash, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)], &[]);
    assert!(playable(&s, CardId::Clash));
    assert_eq!(dealt(&mut s, |s| go(s, CardId::Clash)), 14);
    assert_eq!(energy(&s), 20);
}

/// `Alchemize`: procures one random potion that can be generated in combat, then exhausts.
fn alchemize() {
    let mut s = solo(CardId::Alchemize);
    assert_eq!(s.g.player.potions.iter().flatten().count(), 0);
    go(&mut s, CardId::Alchemize);
    let got: Vec<PotionId> = s.g.player.potions.iter().flatten().map(|p| p.id).collect();
    assert_eq!(got.len(), 1);
    assert!(got[0].def().gen_in_combat);
    assert_eq!(energy(&s), 19);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Alchemize]);
}

/// `FeedingFrenzy`: 0 energy, `FeedingFrenzyPower` 5, a `TemporaryStrengthPower`: +5 Strength this turn only.
fn feeding_frenzy() {
    let mut s = ironclad(&[(CardId::FeedingFrenzy, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[]);
    go(&mut s, CardId::FeedingFrenzy);
    assert_eq!(energy(&s), 20);
    assert_eq!(power(&s, P, PowerId::FeedingFrenzyPower), 5);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 5);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 11);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    assert_eq!(power(&s, P, PowerId::FeedingFrenzyPower), 0);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

/// `HandOfGreed`: 20 damage; a kill pays 20 gold.
fn hand_of_greed() {
    let mut s = solo(CardId::HandOfGreed);
    let g0 = s.g.player.gold;
    assert_eq!(dealt(&mut s, |s| go(s, CardId::HandOfGreed)), 20);
    assert_eq!(s.g.player.gold, g0, "no kill, no gold");
    let mut s = start(CharacterId::Ironclad, &[(CardId::HandOfGreed, 0), (DEF, 0)], &[], &[], &[MonsterId::TenHpMonster, DUMMY]);
    let g0 = s.g.player.gold;
    go(&mut s, CardId::HandOfGreed);
    assert_eq!(s.g.player.gold - g0, 20);
}

/// `RipAndTear`: 7 damage to a random enemy, twice.
fn rip_and_tear() {
    let mut s = start(CharacterId::Ironclad, &[(CardId::RipAndTear, 0), (DEF, 0)], &[], &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let total = hp(&s, a) + hp(&s, b);
    let before = s.g.rngs[Stream::CombatTargets as usize].counter();
    go(&mut s, CardId::RipAndTear);
    assert_eq!(total - hp(&s, a) - hp(&s, b), 14);
    assert_eq!(s.g.rngs[Stream::CombatTargets as usize].counter() - before, 2, "one target roll per hit");
}

// ------------------------------------------------------------------ unplayable cards

/// Curses and statuses that are only keywords: drawn, never playable, harmless at the end of the
/// turn; Ethereal ones exhaust, `PoorSleep` is retained, the Innate ones start in hand.
fn keyword_only_curses_and_statuses() {
    use Keywords as K;
    let table = [
        (CardId::AscendersBane, K::ETERNAL | K::UNPLAYABLE | K::ETHEREAL),
        (CardId::Clumsy, K::UNPLAYABLE | K::ETHEREAL),
        (CardId::Dazed, K::ETHEREAL | K::UNPLAYABLE),
        (CardId::Folly, K::UNPLAYABLE | K::ETERNAL | K::INNATE | K::ETHEREAL),
        (CardId::CurseOfTheBell, K::ETERNAL | K::UNPLAYABLE),
        (CardId::Greed, K::ETERNAL | K::UNPLAYABLE),
        (CardId::Injury, K::UNPLAYABLE),
        (CardId::Soot, K::UNPLAYABLE),
        (CardId::Wound, K::UNPLAYABLE),
        (CardId::PoorSleep, K::UNPLAYABLE | K::RETAIN),
        (CardId::Writhe, K::INNATE | K::UNPLAYABLE),
    ];
    for (id, kw) in table {
        // Ten cards with the curse last in the deck list: only an Innate card is sure to be drawn.
        if kw.contains(K::INNATE) {
            let mut deck = of(DEF, 9);
            deck.push((id, 0));
            let s = ironclad(&deck, &[]);
            assert_eq!(count_in(&s, PileType::Hand, id), 1, "{id:?} is Innate");
        }
        let mut s = solo(id);
        let u = find(&s, PileType::Hand, id);
        assert_eq!(card::keywords(&s.g, u), kw, "{id:?}");
        assert!(!playable(&s, id), "{id:?} is unplayable");
        // Five more cards, so that a discarded card is not simply redrawn.
        for _ in 0..5 {
            put(&mut s, STRIKE, PileType::Draw);
        }
        assert_eq!(turn_loss(&mut s), 0, "{id:?} does nothing at the end of the turn");
        let want = if kw.contains(K::ETHEREAL) {
            PileType::Exhaust
        } else if kw.contains(K::RETAIN) {
            PileType::Hand
        } else {
            PileType::Discard
        };
        assert_eq!(s.g.card(u).pile, want, "{id:?}");
        assert_eq!(s.g.combat().hand.len(), if want == PileType::Hand { 6 } else { 5 }, "{id:?}");
    }
}

/// `OnTurnEndInHand` effects: BadLuck 13 HP loss (unblockable); Burn 2, Decay 2, Infection 3,
/// Wither 3 damage (blockable); Debt 10 gold; Doubt Weak 1; Shame Frail 1; Regret 1 HP per card in hand.
fn turn_end_curses_and_statuses() {
    let mut s = solo(CardId::BadLuck);
    gain_block(&mut s, 50);
    assert_eq!(turn_loss(&mut s), 13);
    for (id, dmg) in [(CardId::Burn, 2), (CardId::Decay, 2), (CardId::Infection, 3), (CardId::Wither, 3)] {
        let mut s = solo(id);
        assert!(!playable(&s, id), "{id:?}");
        assert_eq!(turn_loss(&mut s), dmg, "{id:?}");
        let mut s = solo(id);
        gain_block(&mut s, 50);
        assert_eq!(turn_loss(&mut s), 0, "{id:?} is blockable");
    }
    let mut s = solo(CardId::Debt);
    s.g.player.gold = 25;
    end_turns(&mut s, 1);
    assert_eq!(s.g.player.gold, 15);
    let mut s = solo(CardId::Debt);
    s.g.player.gold = 4;
    assert_eq!((turn_loss(&mut s), s.g.player.gold), (0, 0), "it takes what there is");
    for (id, pw) in [(CardId::Doubt, PowerId::WeakPower), (CardId::Shame, PowerId::FrailPower)] {
        let mut s = solo(id);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, pw), 1, "{id:?}");
    }
    let mut s = solo(CardId::Regret);
    gain_block(&mut s, 50);
    assert_eq!(turn_loss(&mut s), 5, "five cards in hand, unblockable");
    let mut s = solo(CardId::Regret);
    go(&mut s, DEF);
    go(&mut s, DEF);
    gain_block(&mut s, 50);
    assert_eq!(turn_loss(&mut s), 3);
}

/// `Normality`: while it is in hand, no more than 3 cards can be played each turn.
fn normality() {
    let mut s = solo(CardId::Normality);
    let u = find(&s, PileType::Hand, CardId::Normality);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedCards, None), Dec::from_i32(3));
    for _ in 0..3 {
        assert!(playable(&s, DEF));
        go(&mut s, DEF);
    }
    assert!(!playable(&s, DEF), "three cards played this turn");
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedCards, None), Dec::ZERO);
    // Not in hand: no limit.
    let mut s = solo(DEF);
    put(&mut s, CardId::Normality, PileType::Draw);
    for _ in 0..4 {
        go(&mut s, DEF);
    }
    assert!(playable(&s, DEF));
}

/// `Void`: loses 1 energy when drawn; Ethereal.
fn void_card() {
    let mut s = sandbox(CharacterId::Ironclad, &[(CardId::Void, 0), (DEF, 0)], &[], &[]);
    fight(&mut s, &[DUMMY]);
    assert_eq!(energy(&s), 2, "drawn in the opening hand");
    let v = put(&mut s, CardId::Void, PileType::Draw);
    s.with_cx(|cx| CardPileCmd::draw(cx, Dec::ONE, false).map(|_| ()));
    assert_eq!((s.g.card(v).pile, energy(&s)), (PileType::Hand, 1));
    end_turns(&mut s, 1);
    assert_eq!(s.g.card(v).pile, PileType::Exhaust);
}

/// `Guilty`: counts combats on the deck copy and leaves the deck after 5 (`AfterCombatEnd`).
fn guilty() {
    use sts2_content_cards_shared::guilty::COMBATS_SEEN;
    let mut s = start(CharacterId::Ironclad, &[(CardId::Guilty, 0), (STRIKE, 0)], &[], &[], &[MonsterId::OneHpMonster]);
    assert!(!playable(&s, CardId::Guilty));
    let g = s.g.player.deck.iter().copied().find(|c| s.g.card(*c).id == CardId::Guilty).unwrap();
    assert_eq!(s.g.card(g).var_int(Var::Combats), 5);
    let e = e0(&s);
    play(&mut s, STRIKE, Some(e));
    assert!(!s.in_combat());
    assert_eq!(s.g.card(g).state[COMBATS_SEEN], 1);
    assert_eq!(s.g.card(g).var_int(Var::Combats), 4);
    let room = sts2::core::hooks::RoomInfo { room_type: RoomType::Monster, encounter: None, is_combat: true };
    for _ in 0..3 {
        s.with_cx(|cx| hook::after_combat_end(cx, &room));
    }
    assert_eq!(deck_count(&s, CardId::Guilty), 1);
    s.with_cx(|cx| hook::after_combat_end(cx, &room));
    assert_eq!(deck_count(&s, CardId::Guilty), 0, "gone after the fifth combat");
}

/// `ByrdonisEgg`: adds the Hatch option to rest sites (`TryModifyRestSiteOptions`); hatching
/// obtains `Byrdpip`, which turns the egg into `ByrdSwoop`.
fn byrdonis_egg() {
    let mut sim = at_map("SWEEP-EGG", CharacterId::Ironclad);
    sim.with_cx(|cx| {
        let c = run::create_card(cx.g, CardId::ByrdonisEgg);
        CardPileCmd::add_to(cx, c, PileType::Deck)
    });
    travel(&mut sim, MapPointType::RestSite);
    assert_eq!(sim.context(), Context::Choice(SelectKind::RestSite));
    assert!(items(&sim).contains(&ChoiceItem::RestOption(RestOption::Hatch)));
    select_where(&mut sim, |i| *i == ChoiceItem::RestOption(RestOption::Hatch));
    assert!(sim.g.has_relic_of(PlayerId::P0, RelicId::Byrdpip));
    assert_eq!((deck_count(&sim, CardId::ByrdonisEgg), deck_count(&sim, CardId::ByrdSwoop)), (0, 1));
    // Without an egg the option is not there.
    let mut sim = at_map("SWEEP-EGG", CharacterId::Ironclad);
    travel(&mut sim, MapPointType::RestSite);
    assert!(!items(&sim).contains(&ChoiceItem::RestOption(RestOption::Hatch)));
}

/// `LanternKey`: in the third act every unknown room is an event (`ModifyUnknownMapPointRoomTypes`)
/// and the next event is `WarHistorianRepy` (`ModifyNextEvent`).
fn lantern_key() {
    let mut s = sandbox(CharacterId::Ironclad, &[(CardId::LanternKey, 0), (STRIKE, 0)], &[], &[]);
    let all = vec![RoomType::Monster, RoomType::Shop, RoomType::Event];
    s.g.act_index = 1;
    assert_eq!(hook::modify_unknown_map_point_room_types(&s.g, all.clone()), all);
    assert_eq!(hook::modify_next_event(&s.g, EventId::Wellspring), EventId::Wellspring);
    s.g.act_index = 2;
    assert_eq!(hook::modify_unknown_map_point_room_types(&s.g, all.clone()), vec![RoomType::Event]);
    assert_eq!(hook::modify_next_event(&s.g, EventId::Wellspring), EventId::WarHistorianRepy);
    // Drawn in a fight it is just an unplayable card.
    fight(&mut s, &[DUMMY]);
    assert!(!playable(&s, CardId::LanternKey));
}

/// `SpoilsMap`: marks the first treasure room of the second act (`ModifyGeneratedMap`); completing
/// the quest pays 600 gold and removes the card.
fn spoils_map() {
    use sts2_content_cards_shared::spoils_map as sm;
    sts2::init();
    let mut s = Sim::new_run("SWEEP-SPOILS", CharacterId::Ironclad, 0);
    let c = s.with_cx(|cx| {
        let c = run::create_card(cx.g, CardId::SpoilsMap);
        CardPileCmd::add_to(cx, c, PileType::Deck)?;
        Ok(c)
    });
    assert_eq!(s.g.card(c).state[sm::SPOILS_ACT_INDEX], 1, "AfterCreated");
    assert_eq!(s.g.card(c).var_int(Var::Gold), 600);
    s.with_cx(|cx| hook::modify_generated_map(cx, 0));
    assert_eq!(s.g.card(c).state[sm::HAS_SPOILS_COORD], 0, "another act's map is left alone");
    s.with_cx(|cx| hook::modify_generated_map(cx, 1));
    assert_eq!(s.g.card(c).state[sm::HAS_SPOILS_COORD], 1);
    let map = s.g.run().map.as_ref().unwrap();
    let first = map.all_map_points().into_iter().find(|p| map.p(*p).ty == MapPointType::Treasure).unwrap();
    assert_eq!(map.p(first).quests, vec![CardId::SpoilsMap]);
    assert_eq!(map.points.iter().filter(|p| !p.quests.is_empty()).count(), 1);
    let (gold, n) = (s.g.player.gold, s.g.player.deck.len());
    assert_eq!(s.with_cx(|cx| sm::on_quest_complete(cx, c)), 600);
    assert_eq!((s.g.player.gold - gold, s.g.player.deck.len()), (600, n - 1));
}

/// `Disintegration`, `MindRot`, `Sloth`, `WasteAway` (`KnowledgeDemon.IChoosable`): the Knowledge
/// Demon's Curse of Knowledge offers Disintegration and one of the others; the chosen card's
/// `OnChosen` applies its power (6 + round, 1, 3, 1) and no card enters a pile.
fn knowledge_demon_choices() {
    let demon = || {
        sts2::init();
        let mut spec = SandboxSpec::new("SWEEP-DEMON", CharacterId::Ironclad);
        spec.deck = Some(of(DEF, 5));
        spec.relics = Some(Vec::new());
        spec.hp = Some(5000);
        spec.max_hp = Some(5000);
        let mut s = Sim::sandbox(&spec);
        s.start_combat(SandboxCombat::Encounter(EncounterId::KnowledgeDemonBoss));
        s
    };
    let offered = |s: &Sim| -> Vec<CardId> { s.pending_choice().expect("the curse choice").0.cards.iter().map(|c| s.g.card(*c).id).collect() };
    // First fight: the other card each round.
    let mut s = demon();
    for (card, pw, amount) in [(CardId::MindRot, PowerId::MindRotPower, 1), (CardId::Sloth, PowerId::SlothPower, 3), (CardId::WasteAway, PowerId::WasteAwayPower, 1)] {
        assert_eq!(next_move(&s, e0(&s)), "CURSE_OF_KNOWLEDGE_MOVE");
        s.step(Action::EndTurn);
        assert_eq!(s.context(), Context::Choice(SelectKind::ChooseACard));
        assert_eq!(offered(&s), vec![CardId::Disintegration, card]);
        pick_card(&mut s, card);
        assert_eq!(power(&s, P, pw), amount, "{card:?}");
        // Slap, Knowledge Overwhelming, Ponder, then the next curse.
        end_turns(&mut s, 3);
    }
    assert_eq!(power(&s, P, PowerId::DisintegrationPower), 0);
    // Second fight: Disintegration.
    let mut s = demon();
    s.step(Action::EndTurn);
    pick_card(&mut s, CardId::Disintegration);
    assert_eq!(power(&s, P, PowerId::DisintegrationPower), 6);
    for p in [PileType::Hand, PileType::Draw, PileType::Discard, PileType::Exhaust] {
        assert_eq!(count_in(&s, p, CardId::Disintegration) + count_in(&s, p, CardId::MindRot), 0);
    }
}

// ------------------------------------------------------------------ relics

/// `BigHat`: at the start of the first turn, 2 distinct random Ethereal cards of the character's pool.
fn big_hat() {
    let mut s = start(CharacterId::Necrobinder, &of(CardId::DefendNecrobinder, 5), &[RelicId::BigHat], &[], &[DUMMY]);
    let generated: Vec<CardUid> = s.g.combat().hand.iter().copied().filter(|c| s.g.card(*c).id != CardId::DefendNecrobinder).collect();
    assert_eq!(generated.len(), 2);
    assert_ne!(s.g.card(generated[0]).id, s.g.card(generated[1]).id);
    for c in &generated {
        let def = s.g.card(*c).def();
        assert!(def.keywords.contains(Keywords::ETHEREAL));
        assert_eq!(def.pool, Some(CardPoolId::NecrobinderCardPool));
    }
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().hand.len(), 5, "only on the first turn");
}

/// `EmotionChip`: after losing HP, every orb's passive triggers at the start of the next turn.
fn emotion_chip() {
    let run = |relics: &[RelicId], monster: MonsterId| {
        let mut s = start(CharacterId::Defect, &of(CardId::DefendDefect, 5), relics, &[], &[monster]);
        let e = e0(&s);
        let h = hp(&s, e);
        s.with_cx(|cx| sts2::core::prelude::OrbCmd::channel(cx, OrbId::LightningOrb));
        end_turns(&mut s, 1);
        h - hp(&s, e)
    };
    // Lightning's passive is 3 damage at the end of the turn; hit for 1, the chip fires it again.
    assert_eq!(run(&[RelicId::EmotionChip], MonsterId::SingleAttackMoveMonster), 6);
    assert_eq!(run(&[], MonsterId::SingleAttackMoveMonster), 3);
    assert_eq!(run(&[RelicId::EmotionChip], DUMMY), 3, "no HP lost, no trigger");
}

/// `HelicalDart`: playing a Shiv applies `HelicalDartPower` 1, a `TemporaryDexterityPower`.
fn helical_dart() {
    let mut s = start(CharacterId::Silent, &of(CardId::DefendSilent, 5), &[RelicId::HelicalDart], &[], &[DUMMY]);
    let e = e0(&s);
    give(&mut s, CardId::Shiv);
    go(&mut s, CardId::DefendSilent);
    assert_eq!((power(&s, P, PowerId::HelicalDartPower), block(&s, P)), (0, 5));
    play(&mut s, CardId::Shiv, Some(e));
    assert_eq!(power(&s, P, PowerId::HelicalDartPower), 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 1);
    go(&mut s, CardId::DefendSilent);
    assert_eq!(block(&s, P), 5 + 6);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 0, "the Dexterity lasts one turn");
}

/// `MiniRegent`: the first time Stars are spent each turn, 1 Strength.
fn mini_regent() {
    let deck = [(CardId::CloakOfStars, 0), (CardId::CloakOfStars, 0), (CardId::CloakOfStars, 0), (CardId::DefendRegent, 0), (CardId::DefendRegent, 0)];
    let mut s = start(CharacterId::Regent, &deck, &[RelicId::MiniRegent], &[], &[DUMMY]);
    s.with_cx(|cx| {
        cx.combat_mut().stars = 20;
        Ok(())
    });
    go(&mut s, CardId::DefendRegent);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1, "once per turn");
    end_turns(&mut s, 1);
    go(&mut s, CardId::CloakOfStars);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
}

/// `MiniatureTent`: `ShouldDisableRemainingRestSiteOptions` is false, so a second option can be taken.
fn miniature_tent() {
    let rest_options = |sim: &Sim| -> Vec<RestOption> {
        items(sim)
            .iter()
            .filter_map(|i| match i {
                ChoiceItem::RestOption(o) => Some(*o),
                _ => None,
            })
            .collect()
    };
    let mut sim = at_map("SWEEP-TENT", CharacterId::Ironclad);
    sim.with_cx(|cx| RelicCmd::obtain(cx, RelicId::MiniatureTent).map(|_| ()));
    sim.g.creatures[0].hp = 1;
    travel(&mut sim, MapPointType::RestSite);
    select_where(&mut sim, |i| *i == ChoiceItem::RestOption(RestOption::Heal));
    assert_eq!(player_hp(&sim), 1 + 24, "30% of 80");
    assert_eq!(sim.context(), Context::Choice(SelectKind::RestSite));
    assert_eq!(rest_options(&sim), vec![RestOption::Smith { count: 1 }]);
    // Without it, one option ends the visit.
    let mut sim = at_map("SWEEP-TENT", CharacterId::Ironclad);
    travel(&mut sim, MapPointType::RestSite);
    select_where(&mut sim, |i| *i == ChoiceItem::RestOption(RestOption::Heal));
    assert_eq!(sim.context(), Context::Map);
}

/// `OrangeDough`: at the start of the first turn, 2 distinct random Colorless cards.
fn orange_dough() {
    let mut s = start(CharacterId::Regent, &of(CardId::DefendRegent, 12), &[RelicId::OrangeDough], &[], &[DUMMY]);
    let pool = CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool);
    let got: Vec<CardId> = hand_ids(&s).into_iter().filter(|c| pool.contains(c)).collect();
    assert_eq!(got.len(), 2);
    assert_ne!(got[0], got[1]);
    assert_eq!(s.g.combat().hand.len(), 7);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().hand.len(), 5);
}

/// `PhilosophersStone`: +1 max energy; every enemy gets 1 Strength.
fn philosophers_stone() {
    let mut s = sandbox(CharacterId::Ironclad, &of(DEF, 10), &[RelicId::PhilosophersStone], &[]);
    fight(&mut s, &[DUMMY, DUMMY]);
    assert_eq!(energy(&s), 4);
    assert_eq!(power(&s, enemy(&s, 0), PowerId::StrengthPower), 1);
    assert_eq!(power(&s, enemy(&s, 1), PowerId::StrengthPower), 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
}

/// `PowerCell`: at combat start, 2 zero-cost cards move from the draw pile to the hand.
fn power_cell() {
    let mut deck = of(CardId::DefendDefect, 8);
    deck.push((CardId::Claw, 0));
    deck.push((CardId::BeamCell, 0));
    let s = start(CharacterId::Defect, &deck, &[RelicId::PowerCell], &[], &[DUMMY]);
    assert_eq!(hand_ids(&s).len(), 7);
    assert_eq!((count_in(&s, PileType::Hand, CardId::Claw), count_in(&s, PileType::Hand, CardId::BeamCell)), (1, 1));
}

/// `PunchDagger`: on pickup, enchant one card with `Momentum` 5.
fn punch_dagger() {
    let mut sim = at_map("SWEEP-DAGGER", CharacterId::Ironclad);
    sim.g.run_mut().shared_bag.deques =
        vec![(RelicRarity::Common, vec![RelicId::PunchDagger]), (RelicRarity::Uncommon, vec![RelicId::PunchDagger]), (RelicRarity::Rare, vec![RelicId::PunchDagger])];
    travel(&mut sim, MapPointType::Treasure);
    assert_eq!(items(&sim), vec![ChoiceItem::Relic(RelicId::PunchDagger)]);
    sel(&mut sim, 0);
    assert!(sim.g.has_relic_of(PlayerId::P0, RelicId::PunchDagger));
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckForEnchantment));
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (1, 1));
    // Only Attacks can take Momentum.
    assert!(req.cards.iter().all(|c| sim.g.card(*c).ty() == CardType::Attack));
    sel(&mut sim, 0);
    if sim.context() == Context::Choice(SelectKind::DeckForEnchantment) {
        sim.step(Action::Confirm);
    }
    assert_eq!(sim.context(), Context::Map);
    let enchanted: Vec<i32> = sim.g.player.deck.iter().filter_map(|c| sim.g.card(*c).enchant.as_ref()).filter(|e| e.id == EnchantmentId::Momentum).map(|e| e.amount).collect();
    assert_eq!(enchanted, vec![5]);
}

/// `Regalite`: 2 Block whenever the player creates a card in combat.
fn regalite() {
    let mut s = start(CharacterId::Regent, &of(CardId::DefendRegent, 5), &[RelicId::Regalite], &[], &[DUMMY]);
    give(&mut s, CardId::Debris);
    assert_eq!(block(&s, P), 2);
    give(&mut s, CardId::Debris);
    assert_eq!(block(&s, P), 4);
    put(&mut s, CardId::StrikeRegent, PileType::Hand);
    assert_eq!(block(&s, P), 4, "a card that was merely moved is not created");
}

/// `RingOfTheDrake`: draw 2 more cards for the first 3 turns.
fn ring_of_the_drake() {
    let mut s = ironclad(&of(DEF, 40), &[RelicId::RingOfTheDrake]);
    for _ in 0..3 {
        assert_eq!(s.g.combat().hand.len(), 7);
        end_turns(&mut s, 1);
    }
    assert_eq!(s.g.combat().hand.len(), 5);
}

/// `RuinedHelmet`: the first Strength gain of each combat is doubled.
fn ruined_helmet() {
    let mut s = ironclad(&of(DEF, 5), &[RelicId::RuinedHelmet]);
    let by_player = |s: &mut Sim, n: i32| s.with_cx(|cx| sts2::core::prelude::PowerCmd::apply(cx, PowerId::StrengthPower, P, Dec::from_i32(n), Some(P), None).map(|_| ()));
    by_player(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 4);
    by_player(&mut s, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 6);
}

/// `UndyingSigil`: enemies whose Doom is at least their HP deal half damage to the player.
fn undying_sigil() {
    let mut s = start(CharacterId::Necrobinder, &of(CardId::DefendNecrobinder, 5), &[RelicId::UndyingSigil], &[], &[MonsterId::TenHpMonster]);
    let e = e0(&s);
    let ten = |s: &Sim| hook::modify_damage(&s.g, Some(P), Some(e), Dec::from_i32(10), ValueProp::MOVE, None, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0;
    apply_power(&mut s, e, PowerId::DoomPower, 9);
    assert_eq!(ten(&s), Dec::from_i32(10));
    apply_power(&mut s, e, PowerId::DoomPower, 1);
    assert_eq!(ten(&s), Dec::from_i32(5));
}

/// `VitruvianMinion`: cards tagged Minion deal double damage and give double Block.
fn vitruvian_minion() {
    let mut s = start(CharacterId::Regent, &of(CardId::DefendRegent, 5), &[RelicId::VitruvianMinion], &[], &[DUMMY]);
    assert_eq!(dealt(&mut s, |s| {
        give(s, CardId::MinionStrike);
        go(s, CardId::MinionStrike)
    }), 12, "6 doubled");
    let d = find(&s, PileType::Hand, CardId::DefendRegent);
    let dmg = |s: &Sim, src| hook::modify_damage(&s.g, Some(e0(s)), Some(P), Dec::from_i32(7), ValueProp::MOVE, src, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0;
    assert_eq!(dmg(&s, Some(d)), Dec::from_i32(7), "other cards are not doubled");
    let sac = give(&mut s, CardId::MinionSacrifice);
    assert_eq!(hook::modify_block(&s.g, P, Dec::from_i32(7), ValueProp::MOVE, Some(sac), None).0, Dec::from_i32(14));
}

/// `IvoryTile`: after a card that spent 3 or more energy is played, gain 1 energy.
fn ivory_tile() {
    let mut s = ironclad(&[(CardId::Bludgeon, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::IvoryTile]);
    go(&mut s, STRIKE);
    assert_eq!(energy(&s), 19);
    go(&mut s, CardId::Bludgeon);
    assert_eq!(energy(&s), 19 - 3 + 1);
}

/// `NinjaScroll`: 3 Shivs at the start of the first turn.
fn ninja_scroll() {
    let mut s = start(CharacterId::Silent, &of(CardId::DefendSilent, 10), &[RelicId::NinjaScroll], &[], &[DUMMY]);
    assert_eq!(s.g.combat().hand.len(), 8);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Shiv), 3);
    end_turns(&mut s, 1);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Shiv), 0);
}

/// `PrismaticGem`: +1 max energy; card rewards draw from every character's pool.
fn prismatic_gem() {
    let mut s = sandbox(CharacterId::Ironclad, &of(DEF, 5), &[RelicId::PrismaticGem], &[]);
    fight(&mut s, &[DUMMY]);
    assert_eq!(energy(&s), 4);
    let mut s = sandbox(CharacterId::Ironclad, &of(DEF, 5), &[], &[]);
    fight(&mut s, &[DUMMY]);
    assert_eq!(energy(&s), 3);
}

/// `TheAbacus`: 6 Block whenever the draw pile is shuffled.
fn the_abacus() {
    let mut s = ironclad(&of(DEF, 5), &[RelicId::TheAbacus]);
    assert_eq!(block(&s, P), 0, "the opening shuffle does not count");
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 6, "the discard pile was shuffled back for the new hand");
}

/// `VelvetChoker`: +1 max energy; no more than 6 cards can be played each turn.
fn velvet_choker() {
    let mut s = sandbox(CharacterId::Ironclad, &of(DEF, 10), &[RelicId::VelvetChoker], &[]);
    fight(&mut s, &[DUMMY]);
    assert_eq!(energy(&s), 4);
    set_energy(&mut s, 20);
    for _ in 0..5 {
        go(&mut s, DEF);
    }
    give(&mut s, DEF);
    give(&mut s, DEF);
    assert!(playable(&s, DEF));
    go(&mut s, DEF);
    assert!(!playable(&s, DEF), "six cards played this turn");
    end_turns(&mut s, 1);
    assert!(playable(&s, DEF));
}

/// `Circlet`: the placeholder a relic pull falls back to when the grab bag is empty
/// (`RelicFactory`); it does nothing.
fn circlet() {
    let mut sim = at_map("SWEEP-CIRCLET", CharacterId::Ironclad);
    {
        let bag = &mut sim.g.run_mut().shared_bag;
        bag.original.clear();
        for (_, relics) in bag.deques.iter_mut() {
            relics.clear();
        }
    }
    let before = (sim.g.player.gold, sim.g.creatures[0].max_hp, sim.g.player.deck.len());
    travel(&mut sim, MapPointType::Treasure);
    assert_eq!(items(&sim), vec![ChoiceItem::Relic(RelicId::Circlet)]);
    sel(&mut sim, 0);
    assert!(sim.g.has_relic_of(PlayerId::P0, RelicId::Circlet));
    assert_eq!(RelicId::Circlet.def().pool, Some(RelicPoolId::FallbackRelicPool));
    assert_eq!(before.1, sim.g.creatures[0].max_hp);
    assert_eq!(before.2, sim.g.player.deck.len());
    assert!(sim.g.player.gold >= before.0);
}

/// `Byrdpip` (relic and pet): the relic summons the pet at combat start; the pet has 9999 HP,
/// is on the player's side and is never attacked.
fn byrdpip() {
    let mut s = start(CharacterId::Ironclad, &of(DEF, 5), &[RelicId::Byrdpip], &[], &[MonsterId::SingleAttackMoveMonster]);
    let pets = s.g.combat().pets.clone();
    assert_eq!(pets.len(), 1);
    assert_eq!(s.g.monster(pets[0]).id, MonsterId::Byrdpip);
    assert!(s.g.combat().allies.contains(&pets[0]));
    assert_eq!(turn_loss(&mut s), 1, "the enemy hits the player");
    assert_eq!(hp(&s, pets[0]), 9999);
}

/// `PaelsLegion` (relic and pet): the pet is summoned at combat start; the first Block card is
/// doubled, then the relic rests for 2 turns.
fn paels_legion() {
    let mut s = ironclad(&of(DEF, 12), &[RelicId::PaelsLegion]);
    let pets = s.g.combat().pets.clone();
    assert_eq!(pets.len(), 1);
    assert_eq!(s.g.creature(pets[0]).monster_id(), Some(MonsterId::PaelsLegion));
    assert_eq!(hp(&s, pets[0]), 9999);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 10);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 15, "on cooldown");
}

// ------------------------------------------------------------------ potions

/// `BoneBrew`: Summon 15 (Osty with 15/15 HP).
fn bone_brew() {
    let mut s = with_potion(CharacterId::Necrobinder, PotionId::BoneBrew, &of(CardId::DefendNecrobinder, 5));
    // The Necrobinder's starting relic is not here, so there is no Osty yet.
    assert!(s.g.osty_of(PlayerId::P0).is_none());
    drink(&mut s);
    let o = s.g.osty_of(PlayerId::P0).expect("Osty");
    assert_eq!((hp(&s, o), s.g.creature(o).max_hp), (15, 15));
    assert!(s.g.creature(o).is_pet);
    assert!(s.g.player.potions[0].is_none());
}

/// `PotOfGhouls`: 2 Souls into the hand.
fn pot_of_ghouls() {
    let mut s = with_potion(CharacterId::Necrobinder, PotionId::PotOfGhouls, &of(CardId::DefendNecrobinder, 5));
    drink(&mut s);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Soul), 2);
}

/// `CosmicConcoction`: 3 distinct upgraded Colorless cards into the hand.
fn cosmic_concoction() {
    let mut s = with_potion(CharacterId::Regent, PotionId::CosmicConcoction, &of(CardId::DefendRegent, 5));
    drink(&mut s);
    let pool = CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool);
    let new: Vec<CardUid> = s.g.combat().hand.iter().copied().filter(|c| s.g.card(*c).id != CardId::DefendRegent).collect();
    assert_eq!(new.len(), 3);
    assert!(new.iter().all(|c| pool.contains(&s.g.card(*c).id) && (s.g.card(*c).upgrade == 1 || s.g.card(*c).def().max_upgrade == 0)));
    let mut ids: Vec<usize> = new.iter().map(|c| s.g.card(*c).id as usize).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3);
}

/// `KingsCourage`: Forge 15 (a Sovereign Blade with 10 + 15 damage).
fn kings_courage() {
    let mut s = with_potion(CharacterId::Regent, PotionId::KingsCourage, &of(CardId::DefendRegent, 5));
    drink(&mut s);
    assert_eq!(count_in(&s, PileType::Hand, CardId::SovereignBlade), 1);
    assert_eq!(s.g.potion_var(PotionId::KingsCourage, Var::Forge), Dec::from_i32(15));
    assert_eq!(dealt(&mut s, |s| go(s, CardId::SovereignBlade)), 10 + 15);
}

/// `EssenceOfDarkness`: channels a Dark orb for every orb slot.
fn essence_of_darkness() {
    let mut s = with_potion(CharacterId::Defect, PotionId::EssenceOfDarkness, &of(CardId::DefendDefect, 5));
    let slots = s.g.combat().orb_capacity as usize;
    assert_eq!(slots, 3);
    drink(&mut s);
    let orbs: Vec<OrbId> = s.g.combat().orbs.iter().map(|o| o.id).collect();
    assert_eq!(orbs, vec![OrbId::DarkOrb; slots]);
}

/// `PotionOfCapacity`: 2 more orb slots.
fn potion_of_capacity() {
    let mut s = with_potion(CharacterId::Defect, PotionId::PotionOfCapacity, &of(CardId::DefendDefect, 5));
    drink(&mut s);
    assert_eq!(s.g.combat().orb_capacity, 5);
}

/// `GhostInAJar`: Intangible 1.
fn ghost_in_a_jar() {
    let mut s = start(CharacterId::Silent, &of(CardId::DefendSilent, 5), &[], &[PotionId::GhostInAJar], &[MonsterId::MultiAttackMoveMonster]);
    drink(&mut s);
    assert_eq!(power(&s, P, PowerId::IntangiblePower), 1);
    assert_eq!(turn_loss(&mut s), 5, "five hits of 1 stay 1 each");
}

/// `SoldiersStew`: every Strike gains 1 replay this combat.
fn soldiers_stew() {
    let mut s = with_potion(CharacterId::Ironclad, PotionId::SoldiersStew, &[(STRIKE, 0), (STRIKE, 0), (CardId::Bash, 0), (DEF, 0), (DEF, 0)]);
    drink(&mut s);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 12);
    assert_eq!(dealt(&mut s, |s| go(s, CardId::Bash)), 8, "Bash is not a Strike");
}

/// `FairyInABottle`: used automatically when the player would die; heals 30% of max HP.
fn fairy_in_a_bottle() {
    let mut s = start(CharacterId::Ironclad, &of(DEF, 5), &[], &[PotionId::FairyInABottle], &[MonsterId::SingleAttackMoveMonster]);
    assert!(!s.legal_actions().iter().any(|a| matches!(a, Action::UsePotion { .. })), "automatic potions cannot be used by hand");
    s.g.creatures[0].hp = 1;
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 24, "80 * 0.3");
    assert!(s.g.player.potions[0].is_none());
    assert!(s.in_combat() && !s.g.lost);
}

/// `Ashwater`: exhaust any number of cards from the hand.
fn ashwater() {
    let mut s = with_potion(CharacterId::Ironclad, PotionId::Ashwater, &of(STRIKE, 5));
    drink(&mut s);
    assert!(matches!(s.context(), Context::Choice(_)));
    sel(&mut s, 0);
    sel(&mut s, 2);
    s.step(Action::Confirm);
    assert_eq!((s.g.combat().exhaust.len(), s.g.combat().hand.len()), (2, 3));
}

/// `GlowwaterPotion`: exhaust the hand, draw 10.
fn glowwater_potion() {
    let mut s = with_potion(CharacterId::Ironclad, PotionId::GlowwaterPotion, &of(DEF, 20));
    drink(&mut s);
    assert_eq!((s.g.combat().exhaust.len(), s.g.combat().hand.len()), (5, 10));
}

// ------------------------------------------------------------------ enchantments

fn enchanted_strike(ench: EnchantmentId, amount: i32) -> Sim {
    let mut s = sandbox(CharacterId::Ironclad, &[(STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[]);
    let c = s.g.player.deck[0];
    CardCmd::enchant(&mut s.g, ench, c, Dec::from_i32(amount));
    fight(&mut s, &[DUMMY]);
    s
}

/// `Momentum`: the card gains its amount in damage after every play, for the combat.
fn momentum() {
    let mut s = enchanted_strike(EnchantmentId::Momentum, 2);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 8);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 10);
}

/// `Vigorous`: the first play of the combat deals its amount more damage.
fn vigorous() {
    let mut s = enchanted_strike(EnchantmentId::Vigorous, 4);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 10);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

// ------------------------------------------------------------------ monsters, encounters, events

/// The C# test monsters (`Models.Monsters.Mocks` and friends): no act uses them, but every sandbox
/// fight here does. BigDummy 9999 HP, One/TenHpMonster 1 and 10 HP, all doing nothing;
/// SingleAttackMoveMonster hits for 1, MultiAttackMoveMonster for 1 five times.
fn test_monsters() {
    for (m, max_hp, dmg) in [
        (MonsterId::BigDummy, 9999, 0),
        (MonsterId::OneHpMonster, 1, 0),
        (MonsterId::TenHpMonster, 10, 0),
        (MonsterId::SingleAttackMoveMonster, 999, 1),
        (MonsterId::MultiAttackMoveMonster, 999, 5),
    ] {
        let mut s = start(CharacterId::Ironclad, &of(DEF, 5), &[], &[], &[m]);
        assert_eq!(hp(&s, e0(&s)), max_hp, "{m:?}");
        assert_eq!(turn_loss(&mut s), dmg, "{m:?}");
    }
}

fn tank() -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("SWEEP-ENC", CharacterId::Ironclad);
    spec.deck = Some(of(DEF, 5));
    spec.relics = Some(Vec::new());
    spec.hp = Some(5000);
    spec.max_hp = Some(5000);
    Sim::sandbox(&spec)
}

fn monster_ids(sim: &Sim) -> Vec<MonsterId> {
    sim.g.combat().enemies.iter().map(|e| sim.g.monster(*e).id).collect()
}

/// `TunnelerNormal`: a Chomper with `ScreamFirst` and a Tunneler. (No act lists this encounter in
/// the C#: `Hive` only has `TunnelerWeak`. It is run here directly.)
fn tunneler_normal() {
    let mut s = tank();
    s.start_combat(SandboxCombat::Encounter(EncounterId::TunnelerNormal));
    assert_eq!(monster_ids(&s), vec![MonsterId::Chomper, MonsterId::Tunneler]);
    let chomper = e0(&s);
    assert_eq!(s.g.monster(chomper).state[0], 1, "ScreamFirst");
    assert_eq!(next_move(&s, chomper), "SCREECH_MOVE");
    end_turns(&mut s, 1);
    let dazed: usize = [PileType::Hand, PileType::Draw, PileType::Discard].into_iter().map(|p| count_in(&s, p, CardId::Dazed)).sum();
    assert_eq!(dazed, 3, "Screech adds 3 Dazed");
    assert_eq!(next_move(&s, chomper), "CLAMP_MOVE");
}

/// `TheArchitectEventEncounter` and `Architect`, run as a fight: one Architect with 9999 HP whose
/// only move does nothing. (In the game it is only the backdrop of the `TheArchitect` event; see
/// `the_architect_event`.)
fn architect_encounter() {
    let mut s = tank();
    s.start_combat(SandboxCombat::Encounter(EncounterId::TheArchitectEventEncounter));
    assert_eq!(monster_ids(&s), vec![MonsterId::Architect]);
    let en = e0(&s);
    assert_eq!(hp(&s, en), 9999);
    for _ in 0..3 {
        assert_eq!(next_move(&s, en), "NOTHING");
        assert_eq!(turn_loss(&mut s), 0);
    }
}

/// `TheArchitect` (event) generates its `CanonicalEncounter`, `TheArchitectEventEncounter`, on
/// entering the room (`GenerateInternalCombatState`): one Architect, HP rolled 9999. The event
/// itself is dialogue, then Proceed.
fn the_architect_event() {
    let mut sim = at_map("SWEEP-ARCH", CharacterId::Ironclad);
    let before = (player_hp(&sim), sim.g.player.gold, sim.g.player.deck.len());
    sim.debug_enter_event(EventId::TheArchitect);
    assert_eq!(sim.g.run().prerolled_monster_hp, vec![9999]);
    // The Ironclad's first-visit dialogue has two lines.
    assert_eq!(option_keys(&sim), ["THE_ARCHITECT.dialogue.0"]);
    sel(&mut sim, 0);
    assert_eq!(option_keys(&sim), ["PROCEED"]);
    sel(&mut sim, 0);
    assert_eq!(sim.context(), Context::Map);
    assert_eq!((player_hp(&sim), sim.g.player.gold, sim.g.player.deck.len()), before);
}

/// `FakeMerchant` with a Foul Potion: throwing it starts `FakeMerchantEventEncounter` (one
/// `FakeMerchantMonster`, 165 HP, opening with Swipe for 13); winning pays 300 gold and
/// `FakeMerchantsRug`, a relic with no effect.
fn fake_merchant_fight() {
    let mut sim = at_map("SWEEP-FAKE", CharacterId::Ironclad);
    sim.g.player.gold = 500;
    assert!(add_potion_silently(&mut sim.g, PotionId::FoulPotion));
    set_deck(&mut sim, &[STRIKE; 5]);
    sim.debug_enter_event(EventId::FakeMerchant);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
    let throw = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { .. })).expect("the Foul Potion can be thrown");
    sim.step(throw);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(sim.g.combat().encounter, Some(EncounterId::FakeMerchantEventEncounter));
    assert_eq!(monster_ids(&sim), vec![MonsterId::FakeMerchantMonster]);
    let en = e0(&sim);
    assert_eq!(hp(&sim, en), 165);
    assert_eq!(next_move(&sim, en), "SWIPE_MOVE");
    assert_eq!(turn_loss(&mut sim), 13);
    win_fight(&mut sim);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    // `RewardsSet` sorts by kind: gold, potions, relics, cards. The rug is the first relic.
    let got = items(&sim);
    assert_eq!(got[0], ChoiceItem::Gold(300));
    assert_eq!(got.iter().find(|i| matches!(i, ChoiceItem::Relic(_))), Some(&ChoiceItem::Relic(RelicId::FakeMerchantsRug)));
    let (gold, max_hp, deck) = (sim.g.player.gold, sim.g.creatures[0].max_hp, sim.g.player.deck.len());
    sel(&mut sim, 0);
    assert_eq!(sim.g.player.gold, gold + 300);
    select_where(&mut sim, |i| *i == ChoiceItem::Relic(RelicId::FakeMerchantsRug));
    assert!(sim.g.has_relic_of(PlayerId::P0, RelicId::FakeMerchantsRug));
    assert_eq!((sim.g.player.gold, sim.g.creatures[0].max_hp, sim.g.player.deck.len()), (gold + 300, max_hp, deck), "the rug does nothing");
}

/// `TheFutureOfPotions`: trade a potion for a reward of 3 upgraded cards of the character's pool,
/// whose rarity follows the potion's (Common/Token -> Common, Uncommon -> Uncommon, Rare/Event ->
/// Rare) and whose type is rolled per potion (no Powers for Common/Token potions).
fn the_future_of_potions() {
    let trade = |potion: PotionId, potion_rarity: PotionRarity, card_rarity: CardRarity| {
        assert_eq!(potion.def().rarity, potion_rarity, "{potion:?}");
        let mut sim = at_map("SWEEP-FUTURE", CharacterId::Ironclad);
        for p in [potion, PotionId::BlockPotion] {
            assert!(add_potion_silently(&mut sim.g, p));
        }
        assert!(sts2::core::registry::event_b(EventId::TheFutureOfPotions).is_allowed(&sim.g));
        let n = sim.g.player.deck.len();
        sim.debug_enter_event(EventId::TheFutureOfPotions);
        assert_eq!(option_keys(&sim), vec!["THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION"; 2]);
        assert!(!sim.g.player.can_remove_potions);
        sel(&mut sim, 0);
        let left: Vec<PotionId> = sim.g.player.potions.iter().flatten().map(|p| p.id).collect();
        assert_eq!(left, [PotionId::BlockPotion], "{potion:?} was traded");
        let got = items(&sim);
        assert_eq!(got.len(), 1);
        let ChoiceItem::CardPack(pack) = &got[0] else { panic!("expected a card reward") };
        assert_eq!(pack.len(), 3);
        let ty = sim.g.card(pack[0]).ty();
        if matches!(potion_rarity, PotionRarity::Common | PotionRarity::Token) {
            assert_ne!(ty, CardType::Power, "{potion:?}");
        }
        for c in pack {
            let card = sim.g.card(*c);
            assert_eq!(card.id.def().pool, Some(CardPoolId::IroncladCardPool));
            assert_eq!((card.rarity(), card.ty(), card.upgrade), (card_rarity, ty, 1), "{potion:?}: {:?}", card.id);
        }
        let taken = sim.g.card(pack[1]).id;
        sel(&mut sim, 0);
        assert_eq!(sim.context(), Context::Choice(SelectKind::CardReward));
        sel(&mut sim, 1);
        assert_eq!(sim.context(), Context::Map);
        let last = *sim.g.player.deck.last().unwrap();
        assert_eq!((sim.g.player.deck.len(), sim.g.card(last).id, sim.g.card(last).upgrade), (n + 1, taken, 1));
        assert!(sim.g.player.can_remove_potions);
    };
    let by_rarity = |r: PotionRarity| {
        let sim = at_map("SWEEP-FUTURE", CharacterId::Ironclad);
        relic_bag::potion_options(&sim.g, &[]).into_iter().find(|p| p.def().rarity == r && *p != PotionId::BlockPotion).expect("a potion of that rarity")
    };
    trade(by_rarity(PotionRarity::Common), PotionRarity::Common, CardRarity::Common);
    trade(by_rarity(PotionRarity::Uncommon), PotionRarity::Uncommon, CardRarity::Uncommon);
    trade(by_rarity(PotionRarity::Rare), PotionRarity::Rare, CardRarity::Rare);
    trade(PotionId::FoulPotion, PotionRarity::Event, CardRarity::Rare);
    trade(PotionId::PotionShapedRock, PotionRarity::Token, CardRarity::Common);
}
