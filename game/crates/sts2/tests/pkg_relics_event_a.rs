//! Package `relics-event-a`: Ancient / Event relics A-M and `DiamondDiademPower`.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::exec::ChoiceItem;
use sts2::core::hooks::RoomInfo;
use sts2::core::prelude::{combat, rewards, run, CardCmd, CardPileCmd, CreatureCmd, Dec, PlayerCmd, PowerCmd, RelicCmd};
use sts2::core::run::rest::RestOption;
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::run::types::{Phase, Reward};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const IC: CharacterId = CharacterId::Ironclad;
const STRIKE: CardId = CardId::StrikeIronclad;
const DEFEND: CardId = CardId::DefendIronclad;

// ------------------------------------------------------------------ helpers

fn deck_ids(sim: &Sim) -> Vec<CardId> {
    sim.g.player.deck.iter().map(|c| sim.g.card(*c).id).collect()
}

fn deck_count(sim: &Sim, id: CardId) -> usize {
    deck_ids(sim).iter().filter(|c| **c == id).count()
}

fn has_relic(sim: &Sim, id: RelicId) -> bool {
    sim.g.player.relics.iter().any(|r| r.id == id)
}

fn relic_state(sim: &Sim, id: RelicId) -> [i32; 6] {
    sim.g.player.relics.iter().find(|r| r.id == id).expect("relic").state
}

fn max_hp(sim: &Sim) -> i32 {
    sim.g.creatures[0].max_hp
}

fn energy(sim: &Sim) -> i32 {
    sim.g.combat().energy
}

fn set_energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().energy = n;
        Ok(())
    });
}

/// Puts a fresh copy of `id` into the hand.
fn give(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, id);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

fn count_everywhere(sim: &Sim, id: CardId) -> usize {
    ALL_PILES.iter().map(|p| pile_ids(sim, *p).iter().filter(|c| **c == id).count()).sum()
}

fn neow_relics(sim: &Sim) -> Vec<RelicId> {
    let (req, _) = sim.pending_choice().expect("Neow's options");
    req.items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { relic: Some(r), .. } => *r,
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

/// A new run in which Neow offers `want`; that option is picked (through the real event flow).
/// The run is left wherever the pickup leaves it (a pending choice, or the map).
fn neow_run(ch: CharacterId, want: RelicId) -> Sim {
    sts2::init();
    for n in 0..2000 {
        let sim = Sim::new_run(&format!("EVA{n}"), ch, 0);
        if let Some(idx) = neow_relics(&sim).iter().position(|r| *r == want) {
            let mut sim = sim;
            sim.step(Action::Select { idx: idx as u16 });
            assert!(has_relic(&sim, want) || sim.pending_choice().is_some());
            return sim;
        }
    }
    panic!("no seed offers {want:?} at Neow");
}

/// A run standing on the act-1 map having taken a relic without a pickup effect (Booming Conch).
fn at_map(ch: CharacterId) -> Sim {
    let sim = neow_run(ch, RelicId::BoomingConch);
    assert_eq!(sim.context(), Context::Map);
    sim
}

fn obtain(sim: &mut Sim, id: RelicId) {
    sim.with_cx(|cx| RelicCmd::obtain(cx, id).map(|_| ()));
}

fn add_to_deck(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = run::create_card(cx.g, id);
        Ok(CardPileCmd::add_to(cx, c, PileType::Deck)?.card)
    })
}

/// Travels until a combat starts.
fn enter_combat(sim: &mut Sim) {
    let mut guard = 0;
    while !sim.in_combat() {
        let a = sim.legal_actions()[0];
        sim.step(a);
        guard += 1;
        assert!(guard < 200, "never reached a combat");
    }
}

/// Wins the current combat through a real card play, so the room flow (rewards) runs.
fn win_combat(sim: &mut Sim) {
    let last = sim.with_cx(|cx| {
        let enemies = cx.enemies();
        for &e in &enemies[1..] {
            CreatureCmd::kill(cx, e, true)?;
        }
        cx.creature_mut(enemies[0]).hp = 1;
        cx.creature_mut(enemies[0]).block = 0;
        cx.combat_mut().energy = 5;
        Ok(enemies[0])
    });
    give(sim, STRIKE);
    play(sim, STRIKE, Some(last));
    assert!(!sim.in_combat());
}

fn select_item(sim: &mut Sim, pred: impl Fn(&ChoiceItem) -> bool) {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    let idx = req.items.iter().position(pred).unwrap_or_else(|| panic!("no such item in {:?}", req.items)) as u16;
    sim.step(Action::Select { idx });
}

/// Obtains `id` as an extra reward of the next combat: the pickup runs inside a real root, so it
/// may raise player choices. Returns with the relic's first choice pending (or the rewards screen).
fn obtain_via_reward(sim: &mut Sim, id: RelicId) {
    enter_combat(sim);
    run::add_extra_reward(&mut sim.g, Reward::relic(id));
    win_combat(sim);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    select_item(sim, |i| *i == ChoiceItem::Relic(id));
    assert!(has_relic(sim, id) || sim.pending_choice().is_some());
}

fn kind(sim: &Sim) -> SelectKind {
    match sim.context() {
        Context::Choice(k) => k,
        other => panic!("expected a choice, got {other:?}"),
    }
}

fn start(deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game("EVENTA", IC, deck, relics);
    fight(&mut s, monsters);
    s
}

const FIVE: [(CardId, u8); 5] = [(STRIKE, 0), (STRIKE, 0), (DEFEND, 0), (DEFEND, 0), (CardId::Bash, 0)];

fn ten() -> Vec<(CardId, u8)> {
    let mut v = FIVE.to_vec();
    v.extend(FIVE);
    v
}

// ------------------------------------------------------------------ batch 1

#[test]
fn alchemical_coffer_adds_four_slots_and_fills_them() {
    let mut s = at_map(IC);
    let before = s.g.player.potions.len();
    obtain(&mut s, RelicId::AlchemicalCoffer);
    assert_eq!(s.g.player.potions.len(), before + 4);
    assert_eq!(s.g.player.potions.iter().flatten().count(), 4);
}

#[test]
fn arcane_scroll_adds_a_rare_card() {
    let s = neow_run(IC, RelicId::ArcaneScroll);
    assert_eq!(s.context(), Context::Map);
    let deck = deck_ids(&s);
    assert_eq!(deck.len(), 11);
    let added = *deck.last().unwrap();
    assert_eq!(added.def().rarity, CardRarity::Rare);
    assert_eq!(added.def().pool, Some(CardPoolId::IroncladCardPool));
    assert_eq!(s.g.card(*s.g.player.deck.last().unwrap()).upgrade, 0);
}

#[test]
fn archaic_tooth_transcends_the_starter_card_keeping_its_upgrade() {
    for (ch, from, to) in [
        (IC, CardId::Bash, CardId::Break),
        (CharacterId::Silent, CardId::Neutralize, CardId::Suppress),
        (CharacterId::Necrobinder, CardId::Unleash, CardId::Protector),
        (CharacterId::Regent, CardId::FallingStar, CardId::MeteorShower),
        (CharacterId::Defect, CardId::Dualcast, CardId::Quadcast),
    ] {
        let mut s = at_map(ch);
        assert_eq!(deck_count(&s, from), 1);
        obtain(&mut s, RelicId::ArchaicTooth);
        assert_eq!(deck_count(&s, from), 0, "{ch:?}");
        assert_eq!(deck_count(&s, to), 1, "{ch:?}");
        let c = *s.g.player.deck.iter().find(|c| s.g.card(**c).id == to).unwrap();
        assert_eq!(s.g.card(c).upgrade, 0);
    }
    let mut s = at_map(IC);
    let bash = *s.g.player.deck.iter().find(|c| s.g.card(**c).id == CardId::Bash).unwrap();
    CardCmd::upgrade(&mut s.g, bash);
    let n = s.g.player.deck.len();
    obtain(&mut s, RelicId::ArchaicTooth);
    let c = *s.g.player.deck.iter().find(|c| s.g.card(**c).id == CardId::Break).unwrap();
    assert_eq!(s.g.card(c).upgrade, 1);
    assert_eq!(s.g.player.deck.len(), n);
}

#[test]
fn astrolabe_transforms_three_cards_into_upgraded_ones() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::Astrolabe);
    assert_eq!(kind(&s), SelectKind::DeckForTransformation);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (3, 3));
    let picked: Vec<CardUid> = req.cards[..3].to_vec();
    let niche = s.g.rngs[Stream::Niche as usize].counter();
    for _ in 0..3 {
        let a = s.legal_actions()[0];
        s.step(a);
    }
    assert!(has_relic(&s, RelicId::Astrolabe));
    assert_eq!(s.g.player.deck.len(), 10);
    for c in picked {
        assert!(!s.g.player.deck.contains(&c));
    }
    let upgraded: Vec<&CardUid> = s.g.player.deck.iter().filter(|c| s.g.card(**c).upgrade > 0).collect();
    assert_eq!(upgraded.len(), 3);
    // One Niche draw per transformed card.
    assert_eq!(s.g.rngs[Stream::Niche as usize].counter(), niche + 3);
}

#[test]
fn beautiful_bracelet_enchants_three_cards_with_swift_3() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::BeautifulBracelet);
    assert_eq!(kind(&s), SelectKind::DeckForEnchantment);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (3, 3));
    for _ in 0..3 {
        let a = s.legal_actions()[0];
        s.step(a);
    }
    let swift: Vec<i32> = s.g.player.deck.iter().filter_map(|c| s.g.card(*c).enchant.as_ref()).filter(|e| e.id == EnchantmentId::Swift).map(|e| e.amount).collect();
    assert_eq!(swift, vec![3, 3, 3]);
}

#[test]
fn big_mushroom_gains_20_max_hp_and_draws_two_fewer_on_turn_one() {
    let mut s = at_map(IC);
    let before = max_hp(&s);
    obtain(&mut s, RelicId::BigMushroom);
    assert_eq!(max_hp(&s), before + 20);

    let mut s = start(&ten(), &[RelicId::BigMushroom], &[DUMMY]);
    assert_eq!(hand_ids(&s).len(), 3);
    end_turns(&mut s, 1);
    assert_eq!(hand_ids(&s).len(), 5);
}

#[test]
fn biiig_hug_removes_four_cards() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::BiiigHug);
    assert_eq!(kind(&s), SelectKind::DeckForRemoval);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (4, 4));
    for _ in 0..4 {
        let a = s.legal_actions()[0];
        s.step(a);
    }
    assert_eq!(s.g.player.deck.len(), 6);
}

#[test]
fn biiig_hug_adds_a_soot_on_every_shuffle() {
    let mut s = start(&FIVE, &[RelicId::BiiigHug], &[DUMMY]);
    // The opening shuffle is not a `CardPileCmd.Shuffle`.
    assert_eq!(count_everywhere(&s, CardId::Soot), 0);
    end_turns(&mut s, 1);
    assert_eq!(count_everywhere(&s, CardId::Soot), 1);
    end_turns(&mut s, 1);
    assert_eq!(count_everywhere(&s, CardId::Soot), 2);
}

#[test]
fn bing_bong_duplicates_cards_added_to_the_deck_once() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::BingBong);
    add_to_deck(&mut s, CardId::Anger);
    assert_eq!(s.g.player.deck.len(), 12);
    assert_eq!(deck_count(&s, CardId::Anger), 2);
    let c = add_to_deck(&mut s, CardId::Anger);
    assert_eq!(deck_count(&s, CardId::Anger), 4);
    // The copy keeps upgrades.
    CardCmd::upgrade(&mut s.g, c);
    let up = s.with_cx(|cx| {
        let copy = run::clone_card(cx.g, c);
        Ok(CardPileCmd::add_to(cx, copy, PileType::Deck)?.card)
    });
    assert_eq!(s.g.card(up).upgrade, 1);
    assert_eq!(s.g.card(*s.g.player.deck.last().unwrap()).upgrade, 1);
    assert_eq!(deck_count(&s, CardId::Anger), 6);
}

fn generated_rewards(s: &mut Sim, room_type: RoomType) -> Vec<Reward> {
    let room = RoomInfo { room_type, encounter: None, is_combat: true };
    s.with_cx(|cx| rewards::generate(cx, Vec::new(), Some(&room)))
}

#[test]
fn black_star_adds_a_relic_to_elite_rewards_only() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::BlackStar);
    let elite = generated_rewards(&mut s, RoomType::Elite);
    assert_eq!(elite.len(), 1);
    assert!(matches!(elite[0], Reward::Relic { relic: Some(_), .. }));
    assert!(generated_rewards(&mut s, RoomType::Monster).is_empty());
    assert!(generated_rewards(&mut s, RoomType::Boss).is_empty());
    let none = s.with_cx(|cx| rewards::generate(cx, Vec::new(), None));
    assert!(none.is_empty());
}

#[test]
fn blessed_antler_gives_energy_and_three_dazed() {
    let mut s = start(&ten(), &[RelicId::BlessedAntler], &[DUMMY]);
    assert_eq!(energy(&s), 4);
    assert_eq!(count_everywhere(&s, CardId::Dazed), 3);
    // Shuffled into the draw pile before the hand is drawn: 13 cards in draw + hand.
    assert_eq!(hand_ids(&s).len() + pile_ids(&s, PileType::Draw).len(), 13);
    end_turns(&mut s, 1);
    assert_eq!(energy(&s), 4);
    assert_eq!(count_everywhere(&s, CardId::Dazed) + pile_ids(&s, PileType::Exhaust).len(), 3 + pile_ids(&s, PileType::Exhaust).len());
}

#[test]
fn blood_soaked_rose_gives_energy_and_enthralled() {
    let s = start(&FIVE, &[RelicId::BloodSoakedRose], &[DUMMY]);
    assert_eq!(energy(&s), 4);
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::BloodSoakedRose);
    assert_eq!(deck_count(&s, CardId::Enthralled), 1);
}

#[test]
fn bone_tea_upgrades_the_opening_hand_of_one_combat() {
    let mut s = start(&FIVE, &[RelicId::BoneTea], &[DUMMY]);
    assert!(s.g.combat().hand.iter().all(|c| s.g.card(*c).upgrade == 1));
    assert_eq!(relic_state(&s, RelicId::BoneTea)[0], 1);
    let r = s.g.player.relics[0].uid;
    assert!(sts2::core::registry::relic_b(RelicId::BoneTea).is_used_up(&s.g, r));
    // Deck copies are untouched.
    assert!(s.g.player.deck.iter().all(|c| s.g.card(*c).upgrade == 0));
    s.end_combat();
    fight(&mut s, &[DUMMY]);
    assert!(s.g.combat().hand.iter().all(|c| s.g.card(*c).upgrade == 0));
    assert_eq!(relic_state(&s, RelicId::BoneTea)[0], 1);
}

fn ported_encounter(room: RoomType) -> EncounterId {
    sts2::init();
    *EncounterId::ALL
        .iter()
        .find(|e| e.def().room == room && sts2::core::registry::encounter_b(**e).ported())
        .expect("a ported encounter of that room type")
}

#[test]
fn booming_conch_draws_two_more_and_gives_energy_in_elite_fights() {
    let mut s = game("CONCH", IC, &ten(), &[RelicId::BoomingConch]);
    s.start_combat(SandboxCombat::Encounter(ported_encounter(RoomType::Elite)));
    assert_eq!(hand_ids(&s).len(), 7);
    assert_eq!(energy(&s), 4);
    end_turns(&mut s, 1);
    if s.in_combat() {
        assert_eq!(hand_ids(&s).len(), 5);
        assert_eq!(energy(&s), 3);
    }
    let mut s = game("CONCH", IC, &ten(), &[RelicId::BoomingConch]);
    s.start_combat(SandboxCombat::Encounter(ported_encounter(RoomType::Monster)));
    assert_eq!(hand_ids(&s).len(), 5);
    assert_eq!(energy(&s), 3);
}

#[test]
fn brilliant_scarf_makes_the_fifth_card_free() {
    let mut s = start(&FIVE, &[RelicId::BrilliantScarf], &[DUMMY]);
    let d = enemy(&s, 0);
    set_energy(&mut s, 20);
    for _ in 0..3 {
        give(&mut s, STRIKE);
    }
    for i in 0..4 {
        let e = energy(&s);
        play(&mut s, STRIKE, Some(d));
        assert_eq!(energy(&s), e - 1, "play {i}");
    }
    assert_eq!(relic_state(&s, RelicId::BrilliantScarf)[0], 4);
    let r = s.g.player.relics[0].uid;
    assert_eq!(sts2::core::registry::relic_b(RelicId::BrilliantScarf).display_amount(&s.g, r), Some(4));
    let e = energy(&s);
    play(&mut s, CardId::Bash, Some(d));
    assert_eq!(energy(&s), e, "the fifth card is free");
    assert_eq!(sts2::core::registry::relic_b(RelicId::BrilliantScarf).display_amount(&s.g, r), None);
    let e = energy(&s);
    play(&mut s, DEFEND, None);
    assert_eq!(energy(&s), e - 1);
    end_turns(&mut s, 1);
    assert_eq!(relic_state(&s, RelicId::BrilliantScarf)[0], 0);
}

#[test]
fn byrdpip_summons_its_pet_and_hatches_eggs() {
    let s = start(&FIVE, &[RelicId::Byrdpip], &[DUMMY]);
    let pets = &s.g.combat().pets;
    assert_eq!(pets.len(), 1);
    assert_eq!(s.g.monster(pets[0]).id, MonsterId::Byrdpip);

    let mut s = at_map(IC);
    add_to_deck(&mut s, CardId::ByrdonisEgg);
    obtain(&mut s, RelicId::Byrdpip);
    assert_eq!(deck_count(&s, CardId::ByrdonisEgg), 0);
    assert_eq!(deck_count(&s, CardId::ByrdSwoop), 1);
    assert_eq!(s.g.player.deck.len(), 11);
}

#[test]
fn byrdpip_obtained_in_combat_summons_and_transforms_combat_eggs() {
    let mut s = start(&FIVE, &[], &[DUMMY]);
    give(&mut s, CardId::ByrdonisEgg);
    obtain(&mut s, RelicId::Byrdpip);
    assert_eq!(s.g.combat().pets.len(), 1);
    assert_eq!(count_everywhere(&s, CardId::ByrdonisEgg), 0);
    assert_eq!(hand_ids(&s).iter().filter(|c| **c == CardId::ByrdSwoop).count(), 1);
}

#[test]
fn calling_bell_adds_its_curse_and_offers_three_relics() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::CallingBell);
    assert_eq!(deck_count(&s, CardId::CurseOfTheBell), 1);
    assert_eq!(kind(&s), SelectKind::Rewards);
    let (req, _) = s.pending_choice().unwrap();
    let rarities: Vec<RelicRarity> = req
        .items
        .iter()
        .map(|i| match i {
            ChoiceItem::Relic(r) => r.def().rarity,
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(rarities, vec![RelicRarity::Common, RelicRarity::Uncommon, RelicRarity::Rare]);
    let n = s.g.player.relics.len();
    for _ in 0..3 {
        s.step(Action::Select { idx: 0 });
    }
    assert_eq!(s.g.player.relics.len(), n + 3);
}

#[test]
fn choices_paradox_offers_five_retain_cards_on_turn_one() {
    let mut s = start(&ten(), &[RelicId::ChoicesParadox], &[DUMMY]);
    assert_eq!(kind(&s), SelectKind::SimpleGrid);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 5);
    assert_eq!((req.min, req.max), (1, 1));
    let mut ids: Vec<CardId> = req.cards.iter().map(|c| s.g.card(*c).id).collect();
    assert!(ids.iter().all(|c| c.def().pool == Some(CardPoolId::IroncladCardPool)));
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 5);
    s.step(Action::Select { idx: 2 });
    assert_eq!(hand_ids(&s).len(), 6);
    let c = *s.g.combat().hand.last().unwrap();
    assert!(sts2::core::card::has_keyword(&s.g, c, Keywords::RETAIN));
    end_turns(&mut s, 1);
    assert!(s.pending_choice().is_none());
}

#[test]
fn chosen_cheese_gains_one_max_hp_per_combat() {
    let mut s = start(&FIVE, &[RelicId::ChosenCheese], &[MonsterId::OneHpMonster]);
    let before = max_hp(&s);
    let e = enemy(&s, 0);
    play(&mut s, STRIKE, Some(e));
    assert!(!s.in_combat());
    assert_eq!(max_hp(&s), before + 1);
}

#[test]
fn circlet_is_a_stackable_relic_without_behaviour() {
    sts2::init();
    assert!(RelicId::Circlet.def().stackable);
    assert_eq!(RelicId::Circlet.def().rarity, RelicRarity::None);
    assert!(sts2::core::registry::relic_b(RelicId::Circlet).ported());
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::Circlet);
    assert!(has_relic(&s, RelicId::Circlet));
}

#[test]
fn claws_turns_up_to_six_cards_into_mauls() {
    let mut s = at_map(IC);
    let bash = *s.g.player.deck.iter().find(|c| s.g.card(**c).id == CardId::Bash).unwrap();
    CardCmd::upgrade(&mut s.g, bash);
    obtain_via_reward(&mut s, RelicId::Claws);
    assert_eq!(kind(&s), SelectKind::DeckForTransformation);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (0, 6));
    assert!(!req.can_skip);
    let bash_idx = req.cards.iter().position(|c| s.g.card(*c).id == CardId::Bash).unwrap() as u16;
    let strike_idx = req.cards.iter().position(|c| s.g.card(*c).id == STRIKE).unwrap() as u16;
    let transformations = s.g.player_rngs[PStream::Transformations as usize].counter();
    s.step(Action::Select { idx: bash_idx });
    s.step(Action::Select { idx: strike_idx });
    s.step(Action::Confirm);
    assert_eq!(deck_count(&s, CardId::Maul), 2);
    assert_eq!(deck_count(&s, CardId::Bash), 0);
    assert_eq!(deck_count(&s, STRIKE), 4);
    let mut ups: Vec<u8> = s.g.player.deck.iter().filter(|c| s.g.card(**c).id == CardId::Maul).map(|c| s.g.card(*c).upgrade).collect();
    ups.sort();
    assert_eq!(ups, vec![0, 1]);
    assert_eq!(s.g.player.deck.len(), 10);
    assert_eq!(s.g.player_rngs[PStream::Transformations as usize].counter(), transformations);
}

#[test]
fn claws_can_be_confirmed_with_nothing_selected() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::Claws);
    s.step(Action::Confirm);
    assert!(has_relic(&s, RelicId::Claws));
    assert_eq!(deck_count(&s, CardId::Maul), 0);
}

#[test]
fn crossbow_adds_a_free_attack_each_turn() {
    let mut s = start(&ten(), &[RelicId::Crossbow], &[DUMMY]);
    for _ in 0..2 {
        assert_eq!(hand_ids(&s).len(), 6);
        let c = *s.g.combat().hand.last().unwrap();
        assert_eq!(s.g.card(c).ty(), CardType::Attack);
        assert_eq!(s.g.card(c).def().pool, Some(CardPoolId::IroncladCardPool));
        assert_eq!(sts2::core::card::cost_with_modifiers(&s.g, c, true, false), 0);
        end_turns(&mut s, 1);
    }
}

#[test]
fn cursed_pearl_gives_333_gold_and_greed() {
    sts2::init();
    let base = Sim::new_run("EVA0", IC, 0).g.player.gold;
    let s = neow_run(IC, RelicId::CursedPearl);
    assert_eq!(s.g.player.gold, base + 333);
    assert_eq!(deck_count(&s, CardId::Greed), 1);
}

#[test]
fn darkstone_periapt_gains_6_max_hp_per_curse_added() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::DarkstonePeriapt);
    let before = max_hp(&s);
    add_to_deck(&mut s, CardId::Anger);
    assert_eq!(max_hp(&s), before);
    s.with_cx(|cx| CardPileCmd::add_curse_to_deck(cx, CardId::Greed).map(|_| ()));
    assert_eq!(max_hp(&s), before + 6);
}

#[test]
fn daughter_of_the_wind_gives_one_block_per_attack() {
    let mut s = start(&FIVE, &[RelicId::DaughterOfTheWind], &[DUMMY]);
    let d = enemy(&s, 0);
    apply_power(&mut s, P, PowerId::DexterityPower, 3);
    play(&mut s, STRIKE, Some(d));
    // Unpowered: Dexterity does not apply.
    assert_eq!(block(&s, P), 1);
    play(&mut s, DEFEND, None);
    assert_eq!(block(&s, P), 1 + 8);
}

#[test]
fn delicate_frond_fills_the_potion_belt_before_combat() {
    let mut s = game("FROND", IC, &FIVE, &[RelicId::DelicateFrond]);
    let slots = s.g.player.potions.len();
    assert!(slots > 0);
    let counter = s.g.rngs[Stream::CombatPotionGeneration as usize].counter();
    fight(&mut s, &[DUMMY]);
    assert_eq!(s.g.player.potions.iter().flatten().count(), slots);
    // Two draws per potion (rarity roll + pick).
    assert_eq!(s.g.rngs[Stream::CombatPotionGeneration as usize].counter(), counter + 2 * slots as i32);
}
