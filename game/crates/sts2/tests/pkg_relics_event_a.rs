//! Package `relics-event-a`: Ancient / Event relics A-M and `DiamondDiademPower`.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::exec::ChoiceItem;
use sts2::core::hooks::RoomInfo;
use sts2::core::prelude::{combat, rewards, run, CardCmd, CardPileCmd, CreatureCmd, Dec, PlayerCmd, RelicCmd};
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
    // Only on turn 1: no more Dazed are created (the ethereal ones drawn on turn 1 were exhausted).
    assert_eq!(count_everywhere(&s, CardId::Dazed), 3);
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

// ------------------------------------------------------------------ batch 2

use sts2::core::dispatch as hook;
use sts2::core::registry::relic_b;
use sts2::core::run::types::{CardCreationOptions, CardRarityOddsType, CardRewardAlt};

fn uid(sim: &Sim, id: RelicId) -> RelicRef {
    sim.g.player.relics.iter().find(|r| r.id == id).expect("relic").uid
}

/// Unblocked damage of every hit the player took in `events`.
fn hits_on_player(events: &[LogEvent]) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match e {
            LogEvent::Damage { target, unblocked, .. } if *target == P => Some(*unblocked),
            _ => None,
        })
        .collect()
}

fn hits_on(events: &[LogEvent], c: CreatureId) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match e {
            LogEvent::Damage { target, unblocked, .. } if *target == c => Some(*unblocked),
            _ => None,
        })
        .collect()
}

#[test]
fn diamond_diadem_halves_attacks_after_a_turn_of_two_or_fewer_cards() {
    let mut s = start(&ten(), &[RelicId::DiamondDiadem], &[MonsterId::SingleAttackMoveMonster]);
    let e = enemy(&s, 0);
    apply_power(&mut s, e, PowerId::StrengthPower, 10);
    set_energy(&mut s, 20);
    // Two cards: at the threshold (2), the power is applied.
    let (a, b) = (hand_ids(&s)[0], hand_ids(&s)[1]);
    for c in [a, b] {
        let t = if c.def().target == TargetType::AnyEnemy { Some(e) } else { None };
        play(&mut s, c, t);
    }
    assert_eq!(relic_b(RelicId::DiamondDiadem).display_amount(&s.g, uid(&s, RelicId::DiamondDiadem)), Some(2));
    s.drain_events();
    end_turns(&mut s, 1);
    let ev = s.drain_events();
    assert!(ev.iter().any(|x| matches!(x, LogEvent::PowerChanged { power: PowerId::DiamondDiademPower, amount: 1, .. })));
    // (1 + 10) * 0.5 = 5.5 -> 5 (part of it may be blocked by a Defend played above)
    assert_eq!(hits_on_player(&ev).len(), 1);
    assert_eq!(hits_on_player(&ev)[0] + block_absorbed(&ev), 5);
    // Removed at the end of the enemy turn.
    assert_eq!(power(&s, P, PowerId::DiamondDiademPower), 0);
    assert_eq!(relic_state(&s, RelicId::DiamondDiadem)[0], 0);
    // Three cards: no protection.
    set_energy(&mut s, 20);
    for _ in 0..3 {
        let c = hand_ids(&s)[0];
        let t = if c.def().target == TargetType::AnyEnemy { Some(e) } else { None };
        play(&mut s, c, t);
    }
    s.drain_events();
    end_turns(&mut s, 1);
    let ev = s.drain_events();
    assert!(!ev.iter().any(|x| matches!(x, LogEvent::PowerChanged { power: PowerId::DiamondDiademPower, .. })));
    assert_eq!(hits_on_player(&ev).len(), 1);
    assert!(hits_on_player(&ev)[0] + block_absorbed(&ev) == 11);
}

fn block_absorbed(events: &[LogEvent]) -> i32 {
    events
        .iter()
        .filter_map(|e| match e {
            LogEvent::Damage { target, blocked, .. } if *target == P => Some(*blocked),
            _ => None,
        })
        .sum()
}

#[test]
fn diamond_diadem_power_only_halves_powered_attacks_on_its_owner() {
    let mut s = start(&FIVE, &[], &[DUMMY]);
    let e = enemy(&s, 0);
    apply_power(&mut s, P, PowerId::DiamondDiademPower, 1);
    s.drain_events();
    s.with_cx(|cx| {
        CreatureCmd::damage_one(cx, P, Dec::from_i32(9), ValueProp::MOVE, Some(e), None)?;
        CreatureCmd::damage_one(cx, P, Dec::from_i32(9), ValueProp::UNPOWERED | ValueProp::MOVE, Some(e), None)?;
        Ok(())
    });
    // 9 * 0.5 = 4.5 -> 4; unpowered damage is untouched.
    assert_eq!(hits_on_player(&s.drain_events()), vec![4, 9]);
    // The player's own attacks are not halved.
    play(&mut s, STRIKE, Some(e));
    assert_eq!(hits_on(&s.drain_events(), e), vec![6]);
    // It survives the player's turn end and goes away after the enemy's.
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DiamondDiademPower), 0);
}

#[test]
fn distinguished_cape_loses_9_max_hp_and_adds_three_apparitions() {
    let mut s = at_map(IC);
    let before = max_hp(&s);
    obtain(&mut s, RelicId::DistinguishedCape);
    assert_eq!(max_hp(&s), before - 9);
    assert_eq!(deck_count(&s, CardId::Apparition), 3);
    assert_eq!(s.g.player.deck.len(), 13);
}

#[test]
fn dream_catcher_adds_a_card_reward_to_rest_site_heals() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::DreamCatcher);
    let list = s.with_cx(|cx| {
        let mut l = Vec::new();
        let mods = hook::modify_rest_site_heal_rewards(cx, &mut l, false)?;
        assert_eq!(mods.len(), 1);
        Ok(l)
    });
    assert_eq!(list.len(), 1);
    match &list[0] {
        Reward::Card(c) => {
            assert_eq!(c.option_count, 3);
            assert_eq!(c.options, CardCreationOptions::for_room(&s.g, RoomType::Monster).with_flags(sts2::core::run::types::CardCreationFlags::IS_CARD_REWARD));
            assert_eq!(c.options.rarity_odds, CardRarityOddsType::RegularEncounter);
        }
        other => panic!("expected a card reward, got {other:?}"),
    }
}

#[test]
fn driftwood_lets_card_rewards_be_rerolled_once() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::Driftwood);
    enter_combat(&mut s);
    win_combat(&mut s);
    assert_eq!(kind(&s), SelectKind::Rewards);
    assert!(s.g.run().offered_rewards.iter().any(|r| matches!(r, Reward::Card(c) if c.can_reroll)));
    select_item(&mut s, |i| matches!(i, ChoiceItem::CardPack(_)));
    assert_eq!(kind(&s), SelectKind::CardReward);
    let (req, _) = s.pending_choice().unwrap();
    let before = req.cards.clone();
    assert!(req.items.contains(&ChoiceItem::CardRewardAlt(CardRewardAlt::Reroll)));
    select_item(&mut s, |i| *i == ChoiceItem::CardRewardAlt(CardRewardAlt::Reroll));
    assert_eq!(kind(&s), SelectKind::CardReward);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 3);
    assert_ne!(req.cards, before);
    // (C# regenerates the alternatives after a reroll, so REROLL disappears; the engine keeps the
    // list it built when the screen opened - see the core request.)
}

#[test]
fn dusty_tome_adds_an_upgraded_ancient_card() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::DustyTome);
    assert_eq!(s.g.player.deck.len(), 11);
    let c = *s.g.player.deck.last().unwrap();
    let id = s.g.card(c).id;
    assert_eq!(id.def().rarity, CardRarity::Ancient);
    assert_eq!(id.def().pool, Some(CardPoolId::IroncladCardPool));
    assert_ne!(id, CardId::Break);
    assert_eq!(s.g.card(c).upgrade, 1);
    assert_eq!(relic_state(&s, RelicId::DustyTome)[0], id as i32 + 1);
}

#[test]
fn ectoplasm_gives_energy_and_blocks_gold() {
    let s = start(&FIVE, &[RelicId::Ectoplasm], &[DUMMY]);
    assert_eq!(energy(&s), 4);
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::Ectoplasm);
    let gold = s.g.player.gold;
    s.with_cx(|cx| PlayerCmd::gain_gold(cx, Dec::from_i32(50)));
    assert_eq!(s.g.player.gold, gold);
}

#[test]
fn electric_shrymp_imbues_one_card() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::ElectricShrymp);
    assert_eq!(kind(&s), SelectKind::DeckForEnchantment);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (1, 1));
    let picked = req.cards[0];
    s.step(Action::Select { idx: 0 });
    let e = s.g.card(picked).enchant.as_ref().expect("enchanted");
    assert_eq!((e.id, e.amount), (EnchantmentId::Imbued, 1));
    assert_eq!(s.g.player.deck.iter().filter(|c| s.g.card(**c).enchant.is_some()).count(), 1);
}

#[test]
fn ember_tea_gives_2_strength_for_five_combats() {
    let mut s = game("EMBER", IC, &FIVE, &[RelicId::EmberTea]);
    let r = uid(&s, RelicId::EmberTea);
    for i in 0..5 {
        assert_eq!(relic_b(RelicId::EmberTea).display_amount(&s.g, r), Some(5 - i));
        fight(&mut s, &[DUMMY]);
        assert_eq!(power(&s, P, PowerId::StrengthPower), 2, "combat {i}");
        s.end_combat();
    }
    assert!(relic_b(RelicId::EmberTea).is_used_up(&s.g, r));
    fight(&mut s, &[DUMMY]);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    assert_eq!(relic_b(RelicId::EmberTea).display_amount(&s.g, r), Some(0));
}

#[test]
fn empty_cage_removes_two_cards() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::EmptyCage);
    assert_eq!(kind(&s), SelectKind::DeckForRemoval);
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (2, 2));
    s.step(Action::Select { idx: 0 });
    s.step(Action::Select { idx: 1 });
    assert_eq!(s.g.player.deck.len(), 8);
}

#[test]
fn fake_anchor_starts_combat_with_4_block() {
    let s = start(&FIVE, &[RelicId::FakeAnchor], &[DUMMY]);
    assert_eq!(block(&s, P), 4);
    assert_eq!(RelicId::FakeAnchor.def().merchant_cost, 50);
}

#[test]
fn fake_blood_vial_heals_1_on_the_first_turn() {
    let mut s = game("VIAL", IC, &FIVE, &[RelicId::FakeBloodVial]);
    s.g.creatures[0].hp = 40;
    fight(&mut s, &[DUMMY]);
    assert_eq!(player_hp(&s), 41);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 41);
}

#[test]
fn fake_happy_flower_gives_energy_every_fifth_turn() {
    let mut s = start(&FIVE, &[RelicId::FakeHappyFlower], &[DUMMY]);
    let mut seen = Vec::new();
    for _ in 0..10 {
        seen.push(energy(&s));
        end_turns(&mut s, 1);
    }
    assert_eq!(seen, vec![3, 3, 3, 3, 4, 3, 3, 3, 3, 4]);
    assert_eq!(relic_state(&s, RelicId::FakeHappyFlower)[0], 1);
    assert_eq!(relic_b(RelicId::FakeHappyFlower).display_amount(&s.g, uid(&s, RelicId::FakeHappyFlower)), Some(1));
}

#[test]
fn fake_lees_waffle_heals_ten_percent_of_max_hp() {
    let mut s = at_map(IC);
    let max = max_hp(&s);
    s.g.creatures[0].hp = 10;
    obtain(&mut s, RelicId::FakeLeesWaffle);
    assert_eq!(s.g.creatures[0].hp, 10 + max / 10);
    assert_eq!(max, 80);
}

#[test]
fn fake_mango_gains_3_max_hp() {
    let mut s = at_map(IC);
    let (max, hp) = (max_hp(&s), s.g.creatures[0].hp);
    obtain(&mut s, RelicId::FakeMango);
    assert_eq!(max_hp(&s), max + 3);
    assert_eq!(s.g.creatures[0].hp, hp + 3);
}

#[test]
fn fake_merchants_rug_does_nothing() {
    let mut s = at_map(IC);
    let before = (s.g.player.gold, max_hp(&s), s.g.player.deck.len());
    obtain(&mut s, RelicId::FakeMerchantsRug);
    assert!(relic_b(RelicId::FakeMerchantsRug).ported());
    assert_eq!(RelicId::FakeMerchantsRug.def().rarity, RelicRarity::Event);
    assert_eq!(before, (s.g.player.gold, max_hp(&s), s.g.player.deck.len()));
}

#[test]
fn fake_orichalcum_gives_3_block_when_ending_the_turn_without_block() {
    let mut s = start(&FIVE, &[RelicId::FakeOrichalcum], &[DUMMY]);
    s.drain_events();
    end_turns(&mut s, 1);
    let ev = s.drain_events();
    assert!(ev.iter().any(|e| matches!(e, LogEvent::BlockGained { target, amount: 3 } if *target == P)), "{ev:?}");
    play(&mut s, DEFEND, None);
    s.drain_events();
    end_turns(&mut s, 1);
    let ev = s.drain_events();
    assert!(!ev.iter().any(|e| matches!(e, LogEvent::BlockGained { .. })));
}

#[test]
fn fake_snecko_eye_applies_confused() {
    let s = start(&FIVE, &[RelicId::FakeSneckoEye], &[DUMMY]);
    assert_eq!(power(&s, P, PowerId::ConfusedPower), 1);
    let mut s = start(&FIVE, &[], &[DUMMY]);
    obtain(&mut s, RelicId::FakeSneckoEye);
    assert_eq!(power(&s, P, PowerId::ConfusedPower), 1);
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::FakeSneckoEye);
    assert!(has_relic(&s, RelicId::FakeSneckoEye));
}

#[test]
fn fake_strike_dummy_adds_1_damage_to_strikes() {
    let mut s = start(&FIVE, &[RelicId::FakeStrikeDummy], &[DUMMY]);
    let e = enemy(&s, 0);
    set_energy(&mut s, 20);
    s.drain_events();
    play(&mut s, STRIKE, Some(e));
    assert_eq!(hits_on(&s.drain_events(), e), vec![7]);
    play(&mut s, CardId::Bash, Some(e));
    assert_eq!(hits_on(&s.drain_events(), e), vec![8]);
    // Vulnerable: (6 + 1) * 1.5 = 10.5 -> 10
    play(&mut s, STRIKE, Some(e));
    assert_eq!(hits_on(&s.drain_events(), e), vec![10]);
}

#[test]
fn fake_venerable_tea_set_gives_energy_in_the_combat_after_a_rest_site() {
    let mut s = game("TEASET", IC, &FIVE, &[RelicId::FakeVenerableTeaSet]);
    fight(&mut s, &[DUMMY]);
    assert_eq!(energy(&s), 3);
    s.end_combat();
    s.with_cx(|cx| hook::after_room_entered(cx, &RoomInfo { room_type: RoomType::Shop, encounter: None, is_combat: false }));
    assert_eq!(relic_state(&s, RelicId::FakeVenerableTeaSet)[0], 0);
    s.with_cx(|cx| hook::after_room_entered(cx, &RoomInfo { room_type: RoomType::RestSite, encounter: None, is_combat: false }));
    assert_eq!(relic_state(&s, RelicId::FakeVenerableTeaSet)[0], 1);
    fight(&mut s, &[DUMMY]);
    assert_eq!(energy(&s), 4);
    assert_eq!(relic_state(&s, RelicId::FakeVenerableTeaSet)[0], 0);
    end_turns(&mut s, 1);
    assert_eq!(energy(&s), 3);
}

#[test]
fn fiddle_draws_two_more_and_prevents_draws_during_the_turn() {
    let mut s = start(&ten(), &[RelicId::Fiddle], &[DUMMY]);
    assert_eq!(hand_ids(&s).len(), 7);
    let e = enemy(&s, 0);
    give(&mut s, CardId::PommelStrike);
    assert_eq!(hand_ids(&s).len(), 8);
    play(&mut s, CardId::PommelStrike, Some(e));
    assert_eq!(hand_ids(&s).len(), 7, "Pommel Strike's draw is prevented");
    end_turns(&mut s, 1);
    assert_eq!(hand_ids(&s).len(), 7);
}

#[test]
fn fishing_rod_upgrades_a_card_every_third_normal_combat() {
    let mut s = game("ROD", IC, &FIVE, &[RelicId::FishingRod]);
    let r = uid(&s, RelicId::FishingRod);
    let upgraded = |s: &Sim| s.g.player.deck.iter().filter(|c| s.g.card(**c).upgrade > 0).count();
    for i in 1..=6 {
        fight(&mut s, &[MonsterId::OneHpMonster]);
        let e = enemy(&s, 0);
        let c = *hand_ids(&s).iter().find(|c| c.def().ty == CardType::Attack).unwrap();
        let niche = s.g.rngs[Stream::Niche as usize].counter();
        play(&mut s, c, Some(e));
        assert!(!s.in_combat());
        s.end_combat();
        assert_eq!(upgraded(&s), i / 3, "after combat {i}");
        assert_eq!(s.g.rngs[Stream::Niche as usize].counter() - niche, if i % 3 == 0 { 1 } else { 0 });
        assert_eq!(relic_b(RelicId::FishingRod).display_amount(&s.g, r), Some(i as i32 % 3));
    }
}

#[test]
fn fishing_rod_ignores_elite_combats() {
    let mut s = game("ROD", IC, &FIVE, &[RelicId::FishingRod]);
    s.with_cx(|cx| hook::after_combat_end(cx, &RoomInfo { room_type: RoomType::Elite, encounter: None, is_combat: true }));
    assert_eq!(relic_state(&s, RelicId::FishingRod)[0], 0);
    s.with_cx(|cx| hook::after_combat_end(cx, &RoomInfo { room_type: RoomType::Monster, encounter: None, is_combat: true }));
    assert_eq!(relic_state(&s, RelicId::FishingRod)[0], 1);
}

#[test]
fn forgotten_soul_deals_1_damage_to_a_random_enemy_per_exhaust() {
    let mut s = start(&FIVE, &[RelicId::ForgottenSoul], &[DUMMY, DUMMY]);
    let targets = s.g.rngs[Stream::CombatTargets as usize].counter();
    s.drain_events();
    let c = s.g.combat().hand[0];
    s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
    let ev = s.drain_events();
    let hits: Vec<i32> = ev
        .iter()
        .filter_map(|e| match e {
            LogEvent::Damage { target, unblocked, .. } if *target != P => Some(*unblocked),
            _ => None,
        })
        .collect();
    assert_eq!(hits, vec![1]);
    assert_eq!(s.g.rngs[Stream::CombatTargets as usize].counter(), targets + 1);
    // Unpowered: Strength does not add to it.
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    let c = s.g.combat().hand[0];
    s.drain_events();
    s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
    let total: i32 = s
        .drain_events()
        .iter()
        .filter_map(|e| match e {
            LogEvent::Damage { target, unblocked, .. } if *target != P => Some(*unblocked),
            _ => None,
        })
        .sum();
    assert_eq!(total, 1);
}

#[test]
fn fragrant_mushroom_costs_15_hp_and_upgrades_two_random_cards() {
    let mut s = at_map(IC);
    let hp = s.g.creatures[0].hp;
    let niche = s.g.rngs[Stream::Niche as usize].counter();
    obtain(&mut s, RelicId::FragrantMushroom);
    assert_eq!(s.g.creatures[0].hp, hp - 15);
    assert_eq!(s.g.player.deck.iter().filter(|c| s.g.card(**c).upgrade > 0).count(), 2);
    // An unstable shuffle of the 10 upgradable cards: 9 draws.
    assert_eq!(s.g.rngs[Stream::Niche as usize].counter(), niche + 9);
}

fn nimble(s: &Sim, c: CardUid) -> Option<i32> {
    s.g.card(c).enchant.as_ref().filter(|e| e.id == EnchantmentId::Nimble).map(|e| e.amount)
}

#[test]
fn fresnel_lens_enchants_cards_entering_the_deck_and_reward_options() {
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::FresnelLens);
    let c = add_to_deck(&mut s, CardId::ShrugItOff);
    assert_eq!(s.g.player.deck.len(), 11);
    assert_eq!(nimble(&s, c), Some(2));
    assert_eq!(s.g.card(c).id, CardId::ShrugItOff);
    // Curses cannot be enchanted.
    let curse = s.with_cx(|cx| CardPileCmd::add_curse_to_deck(cx, CardId::Greed)).unwrap();
    assert!(s.g.card(curse).enchant.is_none());

    let options = CardCreationOptions::for_room(&s.g, RoomType::Monster);
    let cards = s.with_cx(|cx| rewards::create_for_reward(cx, 3, &options));
    assert_eq!(cards.len(), 3);
    assert!(cards.iter().all(|c| nimble(&s, *c) == Some(2) || s.g.card(*c).enchant.is_none()));
    assert!(cards.iter().any(|c| nimble(&s, *c) == Some(2)));

    let mut shop_cards = vec![s.with_cx(|cx| Ok(run::create_card(cx.g, CardId::Anger)))];
    s.with_cx(|cx| hook::modify_merchant_card_creation_results(cx, &mut shop_cards));
    assert_eq!(nimble(&s, shop_cards[0]), Some(2));
    assert_eq!(s.g.card(shop_cards[0]).id, CardId::Anger);
}

#[test]
fn fur_coat_marks_seven_combat_points() {
    use sts2::core::map::{MapCoord, MapPointType};
    let coords = |s: &Sim| -> Vec<MapCoord> {
        let st = relic_state(s, RelicId::FurCoat);
        let n = (st[1] - 1) as usize;
        (0..n)
            .map(|i| {
                let p = (st[2 + i / 2] as u32 >> (16 * (i % 2))) & 0xFFFF;
                MapCoord { col: (p >> 8) as i32, row: (p & 0xFF) as i32 }
            })
            .collect()
    };
    let mut s = at_map(IC);
    obtain(&mut s, RelicId::FurCoat);
    assert_eq!(relic_state(&s, RelicId::FurCoat)[0], 1);
    let marked = coords(&s);
    assert_eq!(marked.len(), 7);
    let map = s.g.run().map.as_ref().unwrap();
    for c in &marked {
        let p = map.get_point(c.col, c.row).expect("a map point");
        assert!(matches!(map.p(p).ty, MapPointType::Monster | MapPointType::Elite));
    }
    let mut d = marked.clone();
    d.sort();
    d.dedup();
    assert_eq!(d.len(), 7);
    // Its own Rng: no shared stream moves, and the same seed marks the same points.
    let mut again = at_map(IC);
    let before = again.g.rngs.clone();
    obtain(&mut again, RelicId::FurCoat);
    assert_eq!(coords(&again), marked);
    assert!(before == again.g.rngs);
    // Regenerating the same map keeps the marks.
    let st = relic_state(&s, RelicId::FurCoat);
    s.with_cx(|cx| hook::modify_generated_map(cx, 0));
    assert_eq!(relic_state(&s, RelicId::FurCoat), st);
}

#[test]
fn fur_coat_sets_enemies_to_1_hp_at_marked_points_only() {
    for marked in [true, false] {
        let mut s = at_map(IC);
        obtain(&mut s, RelicId::FurCoat);
        let first = run::travelable_coords(&s.g)[0];
        let r = s.g.player.relics.iter_mut().find(|r| r.id == RelicId::FurCoat).unwrap();
        // One marked coordinate: the first travelable point, or a point that is never visited.
        let c = if marked { ((first.col as u32) << 8 | first.row as u32) as i32 } else { (first.col << 8 | 14) as i32 };
        r.state = [1, 2, c, 0, 0, 0];
        s.step(Action::Travel { col: first.col as i8, row: first.row as i8 });
        assert!(s.in_combat());
        let hps: Vec<i32> = s.g.combat().enemies.iter().map(|e| s.g.creature(*e).hp).collect();
        if marked {
            assert!(hps.iter().all(|h| *h == 1), "{hps:?}");
        } else {
            assert!(hps.iter().all(|h| *h > 1), "{hps:?}");
        }
    }
}

#[test]
fn glass_eye_offers_five_card_rewards_by_rarity() {
    let mut s = at_map(IC);
    obtain_via_reward(&mut s, RelicId::GlassEye);
    assert_eq!(kind(&s), SelectKind::Rewards);
    let (req, _) = s.pending_choice().unwrap();
    let rarities: Vec<Vec<CardRarity>> = req
        .items
        .iter()
        .map(|i| match i {
            ChoiceItem::CardPack(cards) => cards.iter().map(|c| s.g.card(*c).rarity()).collect(),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    use CardRarity::{Common as C, Rare as Ra, Uncommon as U};
    assert_eq!(rarities, vec![vec![C; 3], vec![C; 3], vec![U; 3], vec![U; 3], vec![Ra; 3]]);
    // No upgrade rolls.
    let (req, _) = s.pending_choice().unwrap();
    for i in &req.items {
        if let ChoiceItem::CardPack(cards) = i {
            assert!(cards.iter().all(|c| s.g.card(*c).upgrade == 0));
        }
    }
    // Take a card from the first pack.
    s.step(Action::Select { idx: 0 });
    assert_eq!(kind(&s), SelectKind::CardReward);
    s.step(Action::Select { idx: 0 });
    assert_eq!(s.g.player.deck.len(), 11);
    assert_eq!(kind(&s), SelectKind::Rewards);
    assert_eq!(s.pending_choice().unwrap().0.items.len(), 4);
}
