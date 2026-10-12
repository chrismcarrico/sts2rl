//! Package `events-ancient`: the ancients Darv, Nonupeipe, Orobas, Pael, Tanx, Tezcatara, Vakuu.
//!
//! Every ancient's offer is checked against an oracle that replays the C# `GenerateInitialOptions`
//! draws on a fresh copy of the event's Rng, for several seeds and all five characters.

mod common;
#[allow(unused_imports)]
use common::*;
use sts2::core::dotnet::Rng;
use sts2::core::exec::ChoiceItem;
use sts2::core::run::{self, event};
use sts2::*;

// ------------------------------------------------------------------ helpers

const CHARS: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Regent, CharacterId::Necrobinder, CharacterId::Defect];
const SEEDS: [&str; 6] = ["ANC1", "ANC2", "ANC3", "ANC4", "ANC5", "ANC6"];
const ANCIENTS: [EventId; 7] = [EventId::Darv, EventId::Nonupeipe, EventId::Orobas, EventId::Pael, EventId::Tanx, EventId::Tezcatara, EventId::Vakuu];

use CardId::{DefendIronclad as Defend, StrikeIronclad as Strike};

fn settle(sim: &mut Sim) {
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
}

/// A run advanced past Neow to the map. Relics are removed (all of them, or all but the starter
/// relic) and potions cleared, so that results do not depend on what Neow handed out.
fn at_map_with(seed: &str, character: CharacterId, asc: u8, keep_starter: bool) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, character, asc);
    settle(&mut sim);
    sim.g.player.relics.retain(|r| keep_starter && r.id.def().rarity == RelicRarity::Starter);
    for p in sim.g.player.potions.iter_mut() {
        *p = None;
    }
    sim
}

fn at_map(seed: &str, character: CharacterId) -> Sim {
    at_map_with(seed, character, 0, false)
}

/// Replaces the deck with `cards`, in order.
fn set_deck(sim: &mut Sim, cards: &[CardId]) -> Vec<CardUid> {
    let old = sim.g.player.deck.clone();
    sim.with_cx(|cx| core::cmd::card_pile::remove_from_deck(cx, &old));
    cards.iter().map(|id| run::add_starting_card(&mut sim.g, *id)).collect()
}

fn deck_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.player.deck.iter().map(|c| sim.g.card(*c).id).collect()
}

fn has_relic(sim: &Sim, id: RelicId) -> bool {
    sim.g.player.relics.iter().any(|r| r.id == id)
}

fn relic_state(sim: &Sim, id: RelicId) -> [i32; 6] {
    sim.g.player.relics.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no {id:?}")).state
}

/// Puts a bare relic instance in the player's list (no pickup effects).
fn give_relic_silently(sim: &mut Sim, id: RelicId) {
    let uid = RelicRef(sim.g.player.next_relic_uid);
    sim.g.player.next_relic_uid += 1;
    sim.g.player.relics.push(core::state::RelicInst { id, uid, is_wax: false, is_melted: false, stack_count: 1, floor_added: 1, state: [0; 6] });
}

fn set_hp(sim: &mut Sim, hp: i32, max_hp: i32) {
    sim.g.creatures[0].hp = hp;
    sim.g.creatures[0].max_hp = max_hp;
}

/// The current event page's options: (key, locked, relic).
fn options(sim: &Sim) -> Vec<(String, bool, Option<RelicId>)> {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    assert_eq!(req.kind, SelectKind::Event);
    req.items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { key, locked, relic } => (key.clone(), *locked, *relic),
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

/// The relics on offer (`None` for a locked option without a relic).
fn offered(sim: &Sim) -> Vec<Option<RelicId>> {
    options(sim).into_iter().map(|o| o.2).collect()
}

fn page(sim: &Sim) -> String {
    sim.pending_choice().expect("a pending choice").0.page.clone().expect("page key")
}

fn some(ids: &[RelicId]) -> Vec<Option<RelicId>> {
    ids.iter().map(|r| Some(*r)).collect()
}

/// The event's own Rng as it is when the event starts.
fn event_rng(sim: &Sim, id: EventId) -> Rng {
    Rng::new(run::event_seed(&sim.g, id))
}

fn item<T: Copy>(rng: &mut Rng, items: &[T]) -> T {
    rng.next_item(items).expect("non-empty list")
}

/// Option keys are `<EVENT>.pages.INITIAL.options.<RELIC>` and the page is the initial one.
fn assert_ancient_page(sim: &Sim, id: EventId) {
    assert_eq!(page(sim), format!("{}.pages.INITIAL.description", id.slug()));
    for (key, locked, relic) in options(sim) {
        if let Some(r) = relic {
            assert!(!locked);
            assert_eq!(key, format!("{}.pages.INITIAL.options.{}", id.slug(), r.slug()));
        }
    }
}

// ------------------------------------------------------------------ shared ancient behaviour

#[test]
fn ancients_heal_to_full_on_entry() {
    for (i, id) in ANCIENTS.into_iter().enumerate() {
        for asc in [0, 1] {
            let mut sim = at_map_with(SEEDS[i % SEEDS.len()], CHARS[i % CHARS.len()], asc, false);
            set_hp(&mut sim, 10, 80);
            sim.debug_enter_event(id);
            assert_eq!((sim.g.creatures[0].hp, sim.g.creatures[0].max_hp), (80, 80), "{id:?} asc {asc}");
            assert_eq!(options(&sim).len(), 3, "{id:?}");
            assert_ancient_page(&sim, id);
        }
    }
}

#[test]
fn ancients_heal_80_percent_of_missing_hp_at_ascension_2_and_above() {
    for (i, id) in ANCIENTS.into_iter().enumerate() {
        for asc in [2, 10] {
            let mut sim = at_map_with(SEEDS[i % SEEDS.len()], CHARS[(i + 2) % CHARS.len()], asc, false);
            // Missing 70: 70 * 0.8 = 56.
            set_hp(&mut sim, 10, 80);
            sim.debug_enter_event(id);
            assert_eq!((sim.g.creatures[0].hp, sim.g.creatures[0].max_hp), (66, 80), "{id:?} asc {asc}");
            assert_eq!(options(&sim).len(), 3, "{id:?}");
        }
    }
}

#[test]
fn picking_an_option_grants_its_relic_and_finishes() {
    // The deck is whatever Neow left (a starter deck, give or take): every offered relic can be picked up.
    for (i, id) in ANCIENTS.into_iter().enumerate() {
        for idx in 0..3u16 {
            let seed = SEEDS[(i + idx as usize) % SEEDS.len()];
            let ch = CHARS[(i + idx as usize) % CHARS.len()];
            let mut sim = at_map_with(seed, ch, 0, true);
            sim.debug_enter_event(id);
            let opts = options(&sim);
            assert_eq!(opts.len(), 3);
            let (_, locked, relic) = opts[idx as usize].clone();
            if locked {
                continue;
            }
            let relic = relic.expect("an ancient option shows its relic");
            let relics_before = sim.g.player.relics.len();
            sim.step(Action::Select { idx });
            assert!(has_relic(&sim, relic), "{id:?} option {idx} should grant {relic:?}");
            // Exactly one relic was added (Touch of Orobas swaps the starter relic in place).
            assert_eq!(sim.g.player.relics.len(), relics_before + 1, "{id:?} {relic:?}");
            for other in opts.iter().filter_map(|o| o.2).filter(|r| *r != relic) {
                assert!(!has_relic(&sim, other), "{id:?}: {other:?} was not picked");
            }
            // Pickup choices of the relic (if any), then the ancient is done and the map returns.
            settle(&mut sim);
            assert_eq!(sim.context(), Context::Map);
            assert!(has_relic(&sim, relic));
        }
    }
}

// ------------------------------------------------------------------ Nonupeipe

const NONUPEIPE_POOL: [RelicId; 9] = [
    RelicId::BlessedAntler,
    RelicId::BrilliantScarf,
    RelicId::DelicateFrond,
    RelicId::DiamondDiadem,
    RelicId::FurCoat,
    RelicId::Glitter,
    RelicId::JewelryBox,
    RelicId::LoomingFruit,
    RelicId::SignetRing,
];

fn nonupeipe_expected(sim: &Sim, bracelet: bool) -> Vec<Option<RelicId>> {
    let mut rng = event_rng(sim, EventId::Nonupeipe);
    let mut list = NONUPEIPE_POOL.to_vec();
    if bracelet {
        list.push(RelicId::BeautifulBracelet);
    }
    rng.shuffle(&mut list);
    some(&list[..3])
}

#[test]
fn nonupeipe_offers_three_of_its_pool() {
    let mut bracelet_seen = false;
    for seed in SEEDS {
        for ch in CHARS {
            // Four cards Swift can enchant: Beautiful Bracelet joins the pool.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, Strike, Defend, Defend, CardId::Doubt]);
            sim.debug_enter_event(EventId::Nonupeipe);
            let got = offered(&sim);
            assert_eq!(got, nonupeipe_expected(&sim, true), "{seed} {ch:?}");
            assert!(got.iter().all(|r| NONUPEIPE_POOL.contains(&r.unwrap()) || *r == Some(RelicId::BeautifulBracelet)));
            assert!(got[0] != got[1] && got[1] != got[2] && got[0] != got[2]);
            bracelet_seen |= got.contains(&Some(RelicId::BeautifulBracelet));

            // Three enchantable cards (curses do not count): no Beautiful Bracelet.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, Strike, Defend, CardId::Doubt, CardId::Doubt, CardId::Doubt]);
            sim.debug_enter_event(EventId::Nonupeipe);
            let got = offered(&sim);
            assert_eq!(got, nonupeipe_expected(&sim, false), "{seed} {ch:?}");
            assert!(got.iter().all(|r| NONUPEIPE_POOL.contains(&r.unwrap())));
        }
    }
    assert!(bracelet_seen, "Beautiful Bracelet should be offered for some seed");
}

#[test]
fn nonupeipe_already_enchanted_cards_do_not_count_for_the_bracelet() {
    let mut sim = at_map("ANC1", CharacterId::Ironclad);
    let deck = set_deck(&mut sim, &[Strike, Strike, Defend, Defend]);
    // `CanEnchant` is false for a card that already carries a different enchantment.
    core::cmd::card::enchant(&mut sim.g, EnchantmentId::Instinct, deck[0], sts2::core::dotnet::Dec::ONE);
    sim.debug_enter_event(EventId::Nonupeipe);
    assert_eq!(offered(&sim), nonupeipe_expected(&sim, false));
}

// ------------------------------------------------------------------ Tanx

const TANX_POOL: [RelicId; 9] = [
    RelicId::Claws,
    RelicId::Crossbow,
    RelicId::IronClub,
    RelicId::MeatCleaver,
    RelicId::Sai,
    RelicId::SpikedGauntlets,
    RelicId::TanxsWhistle,
    RelicId::ThrowingAxe,
    RelicId::WarHammer,
];

fn tanx_expected(sim: &Sim, boomerang: bool) -> Vec<Option<RelicId>> {
    let mut rng = event_rng(sim, EventId::Tanx);
    let mut list = TANX_POOL.to_vec();
    if boomerang {
        list.push(RelicId::TriBoomerang);
    }
    rng.shuffle(&mut list);
    some(&list[..3])
}

#[test]
fn tanx_offers_three_of_its_pool() {
    let mut boomerang_seen = false;
    for seed in SEEDS {
        for ch in CHARS {
            // Three Attacks (Instinct enchants Attacks only): Tri-Boomerang joins the pool.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, Strike, CardId::Bash, Defend, Defend]);
            sim.debug_enter_event(EventId::Tanx);
            let got = offered(&sim);
            assert_eq!(got, tanx_expected(&sim, true), "{seed} {ch:?}");
            assert!(got[0] != got[1] && got[1] != got[2] && got[0] != got[2]);
            boomerang_seen |= got.contains(&Some(RelicId::TriBoomerang));

            // Two Attacks: the base pool only.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, CardId::Bash, Defend, Defend, Defend, Defend]);
            sim.debug_enter_event(EventId::Tanx);
            let got = offered(&sim);
            assert_eq!(got, tanx_expected(&sim, false), "{seed} {ch:?}");
            assert!(got.iter().all(|r| TANX_POOL.contains(&r.unwrap())));
        }
    }
    assert!(boomerang_seen, "Tri-Boomerang should be offered for some seed");
}

// ------------------------------------------------------------------ Tezcatara

fn tezcatara_expected(sim: &Sim, soup: bool) -> Vec<Option<RelicId>> {
    let mut rng = event_rng(sim, EventId::Tezcatara);
    let mut list = vec![RelicId::VeryHotCocoa, RelicId::YummyCookie];
    if soup {
        list.push(RelicId::NutritiousSoup);
    }
    let a = item(&mut rng, &list);
    let b = item(&mut rng, &[RelicId::BiiigHug, RelicId::Storybook, RelicId::ToastyMittens]);
    let c = item(&mut rng, &[RelicId::GoldenCompass, RelicId::PumpkinCandle, RelicId::ToyBox, RelicId::SealOfGold]);
    some(&[a, b, c])
}

#[test]
fn tezcatara_offers_one_relic_from_each_pool() {
    let mut soup_seen = false;
    for seed in SEEDS {
        for ch in CHARS {
            // A Basic Strike in the deck: Nutritious Soup joins the first pool.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, Defend, Strike]);
            sim.debug_enter_event(EventId::Tezcatara);
            let got = offered(&sim);
            assert_eq!(got, tezcatara_expected(&sim, true), "{seed} {ch:?}");
            soup_seen |= got[0] == Some(RelicId::NutritiousSoup);

            // Pommel Strike has the Strike tag but is not Basic; Bash and Defend are Basic but not Strikes.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, CardId::Bash, CardId::PommelStrike, CardId::TwinStrike]);
            sim.debug_enter_event(EventId::Tezcatara);
            let got = offered(&sim);
            assert_eq!(got, tezcatara_expected(&sim, false), "{seed} {ch:?}");
            assert!([RelicId::VeryHotCocoa, RelicId::YummyCookie].contains(&got[0].unwrap()));
            assert!([RelicId::BiiigHug, RelicId::Storybook, RelicId::ToastyMittens].contains(&got[1].unwrap()));
            assert!([RelicId::GoldenCompass, RelicId::PumpkinCandle, RelicId::ToyBox, RelicId::SealOfGold].contains(&got[2].unwrap()));
        }
    }
    assert!(soup_seen, "Nutritious Soup should be offered for some seed");
}

#[test]
fn tezcatara_every_characters_basic_strike_counts() {
    for (ch, strike) in [
        (CharacterId::Silent, CardId::StrikeSilent),
        (CharacterId::Regent, CardId::StrikeRegent),
        (CharacterId::Necrobinder, CardId::StrikeNecrobinder),
        (CharacterId::Defect, CardId::StrikeDefect),
    ] {
        for seed in SEEDS {
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[strike]);
            sim.debug_enter_event(EventId::Tezcatara);
            assert_eq!(offered(&sim), tezcatara_expected(&sim, true), "{seed} {ch:?}");
        }
    }
}

// ------------------------------------------------------------------ Vakuu

fn vakuu_expected(sim: &Sim) -> Vec<Option<RelicId>> {
    let mut rng = event_rng(sim, EventId::Vakuu);
    let mut l1 = vec![RelicId::BloodSoakedRose, RelicId::WhisperingEarring, RelicId::Fiddle];
    let mut l2 = vec![RelicId::PreservedFog, RelicId::SereTalon, RelicId::DistinguishedCape];
    let mut l3 = vec![RelicId::ChoicesParadox, RelicId::MusicBox, RelicId::LordsParasol, RelicId::JeweledMask];
    rng.shuffle(&mut l1);
    rng.shuffle(&mut l2);
    rng.shuffle(&mut l3);
    some(&[l1[0], l2[0], l3[0]])
}

#[test]
fn vakuu_offers_the_first_of_each_shuffled_pool() {
    let mut seen: Vec<RelicId> = Vec::new();
    // The event's Rng depends on the seed only, so coverage needs many seeds.
    for (i, seed) in (0..40).map(|i| format!("VAKUU{i}")).enumerate() {
        for ch in [CHARS[i % 5], CHARS[(i + 1) % 5]] {
            let mut sim = at_map(&seed, ch);
            sim.debug_enter_event(EventId::Vakuu);
            let got = offered(&sim);
            assert_eq!(got, vakuu_expected(&sim), "{seed} {ch:?}");
            assert!([RelicId::BloodSoakedRose, RelicId::WhisperingEarring, RelicId::Fiddle].contains(&got[0].unwrap()));
            assert!([RelicId::PreservedFog, RelicId::SereTalon, RelicId::DistinguishedCape].contains(&got[1].unwrap()));
            assert!([RelicId::ChoicesParadox, RelicId::MusicBox, RelicId::LordsParasol, RelicId::JeweledMask].contains(&got[2].unwrap()));
            // `Visits` = recorded visits (none) + 1.
            assert_eq!(event::var_int(&sim.g, "Visits"), 1);
            for r in got {
                if !seen.contains(&r.unwrap()) {
                    seen.push(r.unwrap());
                }
            }
        }
    }
    // Every one of the ten relics shows up somewhere.
    assert_eq!(seen.len(), 10, "{seen:?}");
}

#[test]
fn vakuu_distinguished_cape_costs_9_max_hp_and_adds_3_apparitions() {
    for seed in (0..40).map(|i| format!("VAK{i}")) {
        let mut sim = at_map(&seed, CharacterId::Ironclad);
        set_deck(&mut sim, &[Strike, Defend]);
        set_hp(&mut sim, 40, 80);
        sim.debug_enter_event(EventId::Vakuu);
        if offered(&sim)[1] != Some(RelicId::DistinguishedCape) {
            continue;
        }
        sim.step(Action::Select { idx: 1 });
        settle(&mut sim);
        assert!(has_relic(&sim, RelicId::DistinguishedCape));
        // Healed to 80/80 on entry, then 9 max HP lost.
        assert_eq!((sim.g.creatures[0].hp, sim.g.creatures[0].max_hp), (71, 71));
        assert_eq!(deck_ids(&sim), vec![Strike, Defend, CardId::Apparition, CardId::Apparition, CardId::Apparition]);
        return;
    }
    panic!("no seed offers Distinguished Cape");
}

// ------------------------------------------------------------------ Pael

fn pael_expected(sim: &Sim, claw: bool, tooth: bool, legion: bool) -> Vec<Option<RelicId>> {
    let mut rng = event_rng(sim, EventId::Pael);
    let a = item(&mut rng, &[RelicId::PaelsFlesh, RelicId::PaelsHorn, RelicId::PaelsTears]);
    let mut list = vec![RelicId::PaelsWing];
    if claw {
        list.push(RelicId::PaelsClaw);
    }
    if tooth {
        list.push(RelicId::PaelsTooth);
    }
    // list.AddRange(list)
    let twice = [list.clone(), list].concat();
    let mut list = twice;
    list.push(RelicId::PaelsGrowth);
    let b = item(&mut rng, &list);
    let mut list2 = vec![RelicId::PaelsEye, RelicId::PaelsBlood];
    if legion {
        list2.push(RelicId::PaelsLegion);
    }
    let c = item(&mut rng, &list2);
    some(&[a, b, c])
}

#[test]
fn pael_second_pool_depends_on_the_deck() {
    let (mut claw_seen, mut tooth_seen, mut legion_seen) = (false, false, false);
    for seed in SEEDS {
        for ch in CHARS {
            // Three Defends (Goopy) and five removable cards: Claw and Tooth are both in the pool.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, Defend, Defend, Strike, Strike]);
            sim.debug_enter_event(EventId::Pael);
            let got = offered(&sim);
            assert_eq!(got, pael_expected(&sim, true, true, true), "{seed} {ch:?}");
            assert!([RelicId::PaelsFlesh, RelicId::PaelsHorn, RelicId::PaelsTears].contains(&got[0].unwrap()));
            claw_seen |= got[1] == Some(RelicId::PaelsClaw);
            tooth_seen |= got[1] == Some(RelicId::PaelsTooth);
            legion_seen |= got[2] == Some(RelicId::PaelsLegion);

            // Two Defends, four cards: only Wing (twice) and Growth.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, Defend, Strike, Strike]);
            sim.debug_enter_event(EventId::Pael);
            let got = offered(&sim);
            assert_eq!(got, pael_expected(&sim, false, false, true), "{seed} {ch:?}");
            assert!([RelicId::PaelsWing, RelicId::PaelsGrowth].contains(&got[1].unwrap()));

            // Three Defends, but only four removable cards (Ascender's Bane is Eternal): Claw without Tooth.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, Defend, Defend, Strike, CardId::AscendersBane, CardId::AscendersBane]);
            sim.debug_enter_event(EventId::Pael);
            let got = offered(&sim);
            assert_eq!(got, pael_expected(&sim, true, false, true), "{seed} {ch:?}");
            assert!(got[1] != Some(RelicId::PaelsTooth));

            // Five removable cards but two Defends: Tooth without Claw.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, Defend, Strike, Strike, Strike]);
            sim.debug_enter_event(EventId::Pael);
            let got = offered(&sim);
            assert_eq!(got, pael_expected(&sim, false, true, true), "{seed} {ch:?}");
            assert!(got[1] != Some(RelicId::PaelsClaw));
        }
    }
    assert!(claw_seen && tooth_seen && legion_seen, "claw {claw_seen} tooth {tooth_seen} legion {legion_seen}");
}

#[test]
fn pael_does_not_offer_the_legion_to_a_player_with_an_event_pet() {
    for seed in SEEDS {
        for ch in CHARS {
            // A relic that adds a pet.
            for pet_relic in [RelicId::Byrdpip, RelicId::PaelsLegion] {
                let mut sim = at_map(seed, ch);
                set_deck(&mut sim, &[Defend, Defend, Strike, Strike]);
                give_relic_silently(&mut sim, pet_relic);
                sim.debug_enter_event(EventId::Pael);
                let got = offered(&sim);
                assert_eq!(got, pael_expected(&sim, false, false, false), "{seed} {ch:?}");
                assert!([RelicId::PaelsEye, RelicId::PaelsBlood].contains(&got[2].unwrap()));
            }
            // `Player.HasEventPet()` is also true with a Byrdonis Egg in the deck.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Defend, Defend, Strike, CardId::ByrdonisEgg]);
            sim.debug_enter_event(EventId::Pael);
            let got = offered(&sim);
            assert_eq!(got, pael_expected(&sim, false, false, false), "{seed} {ch:?}");
            assert!([RelicId::PaelsEye, RelicId::PaelsBlood].contains(&got[2].unwrap()));
        }
    }
}

// ------------------------------------------------------------------ Darv

/// The relics Darv offers; `true` when the third one is a Dusty Tome.
fn darv_expected(sim: &Sim, act_index: i32) -> (Vec<Option<RelicId>>, bool) {
    let mut rng = event_rng(sim, EventId::Darv);
    let mut sets: Vec<Vec<RelicId>> = vec![
        vec![RelicId::Astrolabe],
        vec![RelicId::BlackStar],
        vec![RelicId::CallingBell],
        vec![RelicId::EmptyCage],
        vec![RelicId::PandorasBox],
        vec![RelicId::RunicPyramid],
        vec![RelicId::SneckoEye],
    ];
    if act_index == 1 {
        sets.push(vec![RelicId::Ectoplasm, RelicId::Sozu]);
    }
    if act_index == 2 {
        sets.push(vec![RelicId::PhilosophersStone, RelicId::VelvetChoker]);
    }
    let mut source: Vec<RelicId> = sets.iter().map(|s| item(&mut rng, s)).collect();
    rng.shuffle(&mut source);
    if rng.next_bool() {
        (some(&[source[0], source[1], RelicId::DustyTome]), true)
    } else {
        (some(&source[..3]), false)
    }
}

/// `DustyTome.SetupForPlayer`: the card the next `PlayerRng.Rewards` draw picks.
fn dusty_tome_expected_card(sim: &mut Sim) -> CardId {
    let transcendence = [CardId::Break, CardId::Suppress, CardId::Protector, CardId::MeteorShower, CardId::Quadcast];
    let items: Vec<CardId> = core::factory::character_cards(&sim.g)
        .into_iter()
        .filter(|c| c.def().rarity == CardRarity::Ancient && !transcendence.contains(c))
        .collect();
    assert!(!items.is_empty());
    let mut rng = sim.g.player_rng(PStream::Rewards).clone();
    item(&mut rng, &items)
}

#[test]
fn darv_offers_by_act_and_sets_up_the_dusty_tome() {
    let (mut tomes, mut plain) = (0, 0);
    let (mut act1_seen, mut act2_seen) = (false, false);
    for seed in SEEDS {
        for ch in CHARS {
            for act in 0..3 {
                let mut sim = at_map(seed, ch);
                set_deck(&mut sim, &[Strike, Defend]);
                sim.g.act_index = act;
                let rewards_before = sim.g.player_rng(PStream::Rewards).counter();
                let tome_card = dusty_tome_expected_card(&mut sim);
                sim.debug_enter_event(EventId::Darv);
                let got = offered(&sim);
                let (expected, tome) = darv_expected(&sim, act as i32);
                assert_eq!(got, expected, "{seed} {ch:?} act {act}");
                assert!(got[0] != got[1] && got[1] != got[2] && got[0] != got[2]);
                for r in got.iter().map(|r| r.unwrap()) {
                    let act1 = [RelicId::Ectoplasm, RelicId::Sozu].contains(&r);
                    let act2 = [RelicId::PhilosophersStone, RelicId::VelvetChoker].contains(&r);
                    assert!(!act1 || act == 1, "{r:?} is offered in the second act only");
                    assert!(!act2 || act == 2, "{r:?} is offered in the third act only");
                    act1_seen |= act1;
                    act2_seen |= act2;
                }
                // The tome is set up (one Rewards draw) when the options are generated, not when it is picked.
                let drawn = sim.g.player_rng(PStream::Rewards).counter() - rewards_before;
                assert_eq!(drawn, if tome { 1 } else { 0 }, "{seed} {ch:?} act {act}");
                if !tome {
                    plain += 1;
                    assert!(!got.contains(&Some(RelicId::DustyTome)));
                    continue;
                }
                tomes += 1;
                assert_eq!(got[2], Some(RelicId::DustyTome));
                sim.step(Action::Select { idx: 2 });
                settle(&mut sim);
                assert_eq!(relic_state(&sim, RelicId::DustyTome)[0], tome_card as i32 + 1, "AncientCard slot");
                // The chosen Ancient card joins the deck, upgraded; nothing else is drawn.
                assert_eq!(deck_ids(&sim), vec![Strike, Defend, tome_card]);
                let added = *sim.g.player.deck.last().unwrap();
                assert!(sim.g.card(added).is_upgraded());
                assert_eq!(sim.g.card(added).rarity(), CardRarity::Ancient);
                assert_eq!(sim.g.player_rng(PStream::Rewards).counter() - rewards_before, 1);
            }
        }
    }
    assert!(tomes >= 20 && plain >= 20, "tomes {tomes} plain {plain}");
    assert!(act1_seen && act2_seen);
}

// ------------------------------------------------------------------ Orobas

#[derive(Debug, PartialEq, Clone, Copy)]
enum Pool3 {
    Touch,
    Tooth,
    Locked,
}

/// Orobas's offer: the first two relics, the third option, and the Sea Glass character (meaningful
/// only when Sea Glass is the first option).
fn orobas_expected(sim: &Sim, touch: bool, tooth: bool) -> (RelicId, RelicId, Pool3, CharacterId) {
    let mut rng = event_rng(sim, EventId::Orobas);
    let own = sim.g.player.character;
    let others: Vec<CharacterId> = CHARS.iter().copied().filter(|c| *c != own).collect();
    assert_eq!(others.len(), 4);
    let sea_glass_character = item(&mut rng, &others);
    let mut list = vec![RelicId::ElectricShrymp, RelicId::GlassEye, RelicId::SandCastle];
    list.push(if rng.next_float(1.0) < 0.3333333f32 { RelicId::PrismaticGem } else { RelicId::SeaGlass });
    let a = item(&mut rng, &list);
    let b = item(&mut rng, &[RelicId::AlchemicalCoffer, RelicId::Driftwood, RelicId::RadiantPearl]);
    let mut pool3 = Vec::new();
    if touch {
        pool3.push(Pool3::Touch);
    }
    if tooth {
        pool3.push(Pool3::Tooth);
    }
    if pool3.is_empty() {
        pool3.push(Pool3::Locked);
    }
    let c = item(&mut rng, &pool3);
    (a, b, c, sea_glass_character)
}

fn starter_of(ch: CharacterId) -> (RelicId, RelicId, CardId, CardId) {
    match ch {
        CharacterId::Ironclad => (RelicId::BurningBlood, RelicId::BlackBlood, CardId::Bash, CardId::Break),
        CharacterId::Silent => (RelicId::RingOfTheSnake, RelicId::RingOfTheDrake, CardId::Neutralize, CardId::Suppress),
        CharacterId::Regent => (RelicId::DivineRight, RelicId::DivineDestiny, CardId::FallingStar, CardId::MeteorShower),
        CharacterId::Necrobinder => (RelicId::BoundPhylactery, RelicId::PhylacteryUnbound, CardId::Unleash, CardId::Protector),
        _ => (RelicId::CrackedCore, RelicId::InfusedCore, CardId::Dualcast, CardId::Quadcast),
    }
}

fn assert_orobas_offer(sim: &Sim, touch: bool, tooth: bool, what: &str) -> (RelicId, RelicId, Pool3, CharacterId) {
    let e = orobas_expected(sim, touch, tooth);
    let opts = options(sim);
    assert_eq!(opts.len(), 3);
    assert_eq!(opts[0].2, Some(e.0), "{what}");
    assert_eq!(opts[1].2, Some(e.1), "{what}");
    match e.2 {
        Pool3::Touch => assert_eq!((opts[2].1, opts[2].2), (false, Some(RelicId::TouchOfOrobas)), "{what}"),
        Pool3::Tooth => assert_eq!((opts[2].1, opts[2].2), (false, Some(RelicId::ArchaicTooth)), "{what}"),
        Pool3::Locked => {
            assert_eq!((opts[2].1, opts[2].2), (true, None), "{what}");
            assert_eq!(opts[2].0, "OROBAS.pages.INITIAL.options.OPTION_POOL_3_LOCKED");
        }
    }
    e
}

#[test]
fn orobas_third_option_depends_on_starter_relic_and_starter_card() {
    let (mut touch_seen, mut tooth_seen, mut gem_seen, mut glass_seen) = (false, false, false, false);
    // The event's Rng depends on the seed only, so coverage needs many seeds.
    for (i, seed) in (0..40).map(|i| format!("OROBAS{i}")).enumerate() {
        let seed = seed.as_str();
        for ch in [CHARS[i % 5], CHARS[(i + 2) % 5]] {
            let what = format!("{seed} {ch:?}");
            let (starter_relic, _, starter_card, _) = starter_of(ch);

            // Starter relic and transcendence starter card: Touch of Orobas or Archaic Tooth.
            let mut sim = at_map_with(seed, ch, 0, true);
            assert!(has_relic(&sim, starter_relic), "{what}: the starter relic survives Neow");
            set_deck(&mut sim, &[Strike, starter_card, Defend]);
            sim.debug_enter_event(EventId::Orobas);
            let e = assert_orobas_offer(&sim, true, true, &what);
            touch_seen |= e.2 == Pool3::Touch;
            tooth_seen |= e.2 == Pool3::Tooth;
            gem_seen |= e.0 == RelicId::PrismaticGem;
            glass_seen |= e.0 == RelicId::SeaGlass;

            // Starter relic only.
            let mut sim = at_map_with(seed, ch, 0, true);
            set_deck(&mut sim, &[Strike, Defend]);
            sim.debug_enter_event(EventId::Orobas);
            assert_eq!(assert_orobas_offer(&sim, true, false, &what).2, Pool3::Touch);

            // Starter card only.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, Defend, starter_card]);
            sim.debug_enter_event(EventId::Orobas);
            assert_eq!(assert_orobas_offer(&sim, false, true, &what).2, Pool3::Tooth);

            // Neither: a locked option. The first two can still be picked.
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, Defend]);
            sim.debug_enter_event(EventId::Orobas);
            let e = assert_orobas_offer(&sim, false, false, &what);
            assert_eq!(e.2, Pool3::Locked);
            assert_eq!(sim.legal_actions().len(), 2, "{what}: the locked option cannot be chosen");
            sim.step(Action::Select { idx: 1 });
            assert!(has_relic(&sim, e.1));
        }
    }
    assert!(touch_seen && tooth_seen && gem_seen && glass_seen, "touch {touch_seen} tooth {tooth_seen} gem {gem_seen} glass {glass_seen}");
}

#[test]
fn orobas_touch_of_orobas_is_set_up_with_the_starter_relic_and_its_upgrade() {
    for ch in CHARS {
        let (starter_relic, upgraded_relic, _, _) = starter_of(ch);
        for seed in SEEDS {
            let mut sim = at_map_with(seed, ch, 0, true);
            set_deck(&mut sim, &[Strike, Defend]);
            sim.debug_enter_event(EventId::Orobas);
            assert_eq!(offered(&sim)[2], Some(RelicId::TouchOfOrobas));
            sim.step(Action::Select { idx: 2 });
            settle(&mut sim);
            // StarterRelic / UpgradedRelic slots: relic id + 1.
            let state = relic_state(&sim, RelicId::TouchOfOrobas);
            assert_eq!((state[0], state[1]), (starter_relic as i32 + 1, upgraded_relic as i32 + 1), "{seed} {ch:?}");
            assert!(!has_relic(&sim, starter_relic));
            assert!(has_relic(&sim, upgraded_relic));
            assert_eq!(sim.g.player.relics.len(), 2);
        }
    }
}

#[test]
fn orobas_touch_of_orobas_uses_the_first_starter_relic() {
    // `GetStarterRelic`: the first Starter-rarity relic in the player's list, whatever the character.
    let mut sim = at_map("ANC1", CharacterId::Ironclad);
    set_deck(&mut sim, &[Strike, Defend]);
    give_relic_silently(&mut sim, RelicId::Anchor);
    give_relic_silently(&mut sim, RelicId::CrackedCore);
    give_relic_silently(&mut sim, RelicId::BurningBlood);
    sim.debug_enter_event(EventId::Orobas);
    assert_eq!(offered(&sim)[2], Some(RelicId::TouchOfOrobas));
    sim.step(Action::Select { idx: 2 });
    settle(&mut sim);
    let state = relic_state(&sim, RelicId::TouchOfOrobas);
    assert_eq!((state[0], state[1]), (RelicId::CrackedCore as i32 + 1, RelicId::InfusedCore as i32 + 1));
    assert!(has_relic(&sim, RelicId::InfusedCore) && has_relic(&sim, RelicId::BurningBlood) && !has_relic(&sim, RelicId::CrackedCore));
}

#[test]
fn orobas_archaic_tooth_transforms_the_starter_card() {
    for ch in CHARS {
        let (_, _, starter_card, ancient_card) = starter_of(ch);
        for seed in SEEDS {
            let mut sim = at_map(seed, ch);
            set_deck(&mut sim, &[Strike, starter_card, Defend]);
            sim.debug_enter_event(EventId::Orobas);
            assert_eq!(offered(&sim)[2], Some(RelicId::ArchaicTooth));
            sim.step(Action::Select { idx: 2 });
            settle(&mut sim);
            assert!(has_relic(&sim, RelicId::ArchaicTooth));
            let mut deck = deck_ids(&sim);
            deck.sort_by_key(|c| *c as i32);
            let mut want = vec![Strike, ancient_card, Defend];
            want.sort_by_key(|c| *c as i32);
            assert_eq!(deck, want, "{seed} {ch:?}");
        }
    }
}

#[test]
fn orobas_sea_glass_is_set_up_with_another_character() {
    let mut picked = 0;
    for ch in CHARS {
        for seed in (0..40).map(|i| format!("ORO{i}")) {
            let mut sim = at_map(&seed, ch);
            set_deck(&mut sim, &[Strike, Defend]);
            sim.debug_enter_event(EventId::Orobas);
            let e = assert_orobas_offer(&sim, false, false, &seed);
            if e.0 != RelicId::SeaGlass {
                continue;
            }
            assert_ne!(e.3, ch);
            sim.step(Action::Select { idx: 0 });
            // CharacterId slot: character id + 1.
            assert_eq!(relic_state(&sim, RelicId::SeaGlass)[0], e.3 as i32 + 1, "{seed} {ch:?}");
            // Sea Glass shows 15 cards of that character's pool.
            assert_eq!(sim.context(), Context::Choice(SelectKind::SimpleGridForRewards));
            let (req, _) = sim.pending_choice().unwrap();
            assert_eq!(req.cards.len(), 15);
            let pool = core::factory::unlocked_cards(e.3.def().card_pool.unwrap());
            assert!(req.cards.iter().all(|c| pool.contains(&sim.g.card(*c).id)), "{seed} {ch:?}");
            picked += 1;
        }
    }
    assert!(picked >= 5, "Sea Glass picked {picked} times");
}
