//! Co-op: the multiplayer content pass of packages `relics-event-a` and `relics-event-b` (Ancient and
//! Event relics). Every relic here belongs to one player and must leave the other one alone; a few
//! relics depend on the number of players.

use sts2::core::dispatch as hook;
use sts2::core::prelude::{AutoPlayType, CardCreationOptions, CardRewardAlt, Dec, RelicCmd, RestOption, Reward};
use sts2::core::registry::relic_b;
use sts2::core::run;
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// Two players: P0 (Ironclad) holds `relics`, P1 (Silent) holds none.
fn coop(seed: &str, deck0: Option<Vec<(CardId, u8)>>, relics: &[RelicId]) -> Sim {
    sts2::init();
    let mut a = SandboxSpec::new(seed, CharacterId::Ironclad);
    a.deck = deck0;
    a.relics = Some(relics.to_vec());
    let mut b = SandboxSpec::new(seed, CharacterId::Silent);
    b.relics = Some(Vec::new());
    Sim::sandbox_coop(&[a, b])
}

fn relic_state(sim: &Sim, p: PlayerId, id: RelicId) -> [i32; 6] {
    sim.g.player(p).relics.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("{p:?} has no {id:?}")).state
}

fn ids(sim: &Sim, cards: &[CardUid]) -> Vec<CardId> {
    cards.iter().map(|c| sim.g.card(*c).id).collect()
}

/// Plays the first enemy-targeted card (a Strike) in `p`'s hand.
fn play_any(sim: &mut Sim, p: PlayerId) {
    let a = sim.legal_actions_for(p).iter().copied().find(|a| matches!(a, Action::PlayCard { target: Some(_), .. })).expect("a card to play");
    sim.step_as(p, a);
}

// ------------------------------------------------------------------ owner filters of player hooks

#[test]
fn value_hooks_that_receive_a_player_only_change_their_owner() {
    let mut sim = coop("MPRB1", None, &[RelicId::Ectoplasm, RelicId::Sozu, RelicId::RunicPyramid, RelicId::PaelsBlood, RelicId::SilverCrucible]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    assert_eq!(sim.g.pc(P0).energy, 5);
    assert_eq!(sim.g.pc(P1).energy, 3);
    assert_eq!(sim.g.pc(P0).hand.len(), 6);
    assert_eq!(sim.g.pc(P1).hand.len(), 5);
    let g = &sim.g;
    // ModifyMaxEnergy (Ectoplasm +1, Sozu +1)
    assert_eq!(hook::modify_max_energy(g, P0, Dec::from_i32(3)), Dec::from_i32(5));
    assert_eq!(hook::modify_max_energy(g, P1, Dec::from_i32(3)), Dec::from_i32(3));
    // ModifyGoldGained (Ectoplasm)
    assert_eq!(hook::modify_gold_gained(g, P0, Dec::from_i32(10)).0, Dec::ZERO);
    assert_eq!(hook::modify_gold_gained(g, P1, Dec::from_i32(10)).0, Dec::from_i32(10));
    // ShouldProcurePotion (Sozu: `player != Owner`)
    assert!(!hook::should_procure_potion(g, P0, PotionId::FirePotion));
    assert!(hook::should_procure_potion(g, P1, PotionId::FirePotion));
    // ShouldFlush (RunicPyramid: `player != Owner`)
    assert!(!hook::should_flush(g, P0));
    assert!(hook::should_flush(g, P1));
    // ModifyHandDraw (PaelsBlood +1)
    assert_eq!(hook::modify_hand_draw(g, P0, Dec::from_i32(5)).0, Dec::from_i32(6));
    assert_eq!(hook::modify_hand_draw(g, P1, Dec::from_i32(5)).0, Dec::from_i32(5));
    // ShouldGenerateTreasure (SilverCrucible skips its owner's first chest only)
    assert!(!hook::should_generate_treasure(g, P0));
    assert!(hook::should_generate_treasure(g, P1));
}

#[test]
fn reward_and_rest_site_hooks_only_change_their_owners_screens() {
    let mut sim = coop("MPRB2", None, &[RelicId::BlackStar, RelicId::MeatCleaver, RelicId::PaelsWing]);
    let elite = run::room_info_for(RoomType::Elite);
    for (p, extra) in [(P0, 1), (P1, 0)] {
        let mut rewards: Vec<Reward> = Vec::new();
        sim.with_cx(|cx| hook::modify_rewards(cx, p, &mut rewards, Some(&elite)).map(|_| ()));
        assert_eq!(rewards.len(), extra, "BlackStar's relic reward for {p:?}");
        let mut options: Vec<RestOption> = Vec::new();
        sim.with_cx(|cx| hook::modify_rest_site_options(cx, p, &mut options).map(|_| ()));
        assert_eq!(options.contains(&RestOption::Cook), p == P0, "MeatCleaver's Cook option for {p:?}");
        let Reward::Card(reward) = Reward::cards(CardCreationOptions::for_room(&sim.g, p, RoomType::Monster), 3) else { unreachable!() };
        let mut alts: Vec<CardRewardAlt> = Vec::new();
        sim.with_cx(|cx| hook::modify_card_reward_alternatives(cx, p, &reward, &mut alts).map(|_| ()));
        assert_eq!(alts.iter().any(|a| matches!(a, CardRewardAlt::Custom { owner: RelicId::PaelsWing, .. })), p == P0, "PaelsWing's sacrifice for {p:?}");
    }
}

#[test]
fn turn_one_relics_act_for_their_owner_only() {
    // BlessedAntler: +1 energy and 3 Dazed shuffled into its owner's draw pile; BigMushroom: 2 fewer cards.
    let mut sim = coop("MPRB3", None, &[RelicId::BlessedAntler, RelicId::BigMushroom]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let count = |sim: &Sim, p: PlayerId| {
        let pc = sim.g.pc(p);
        ids(sim, &pc.draw).iter().chain(ids(sim, &pc.hand).iter()).filter(|c| **c == CardId::Dazed).count()
    };
    assert_eq!(count(&sim, P0), 3);
    assert_eq!(count(&sim, P1), 0);
    assert!(sim.g.pc(P0).hand.iter().chain(&sim.g.pc(P0).draw).all(|c| sim.g.card(*c).owner == P0));
    assert_eq!(sim.g.pc(P0).energy, 4);
    assert_eq!(sim.g.pc(P1).energy, 3);
    assert_eq!(sim.g.pc(P0).hand.len(), 3);
    assert_eq!(sim.g.pc(P1).hand.len(), 5);
}

#[test]
fn pets_and_powers_of_a_relic_go_to_its_owner() {
    let mut sim = coop("MPRB4", None, &[RelicId::Byrdpip, RelicId::SneckoEye]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    assert_eq!(sim.g.pc(P0).pets.len(), 1);
    assert!(sim.g.pc(P1).pets.is_empty());
    let pet = sim.g.pc(P0).pets[0];
    assert_eq!(sim.g.creature(pet).pet_owner, Some(P0));
    assert!(sim.g.has_power(P0.creature(), PowerId::ConfusedPower));
    assert!(!sim.g.has_power(P1.creature(), PowerId::ConfusedPower));
    // SneckoEye's +2 draw is its owner's (Confused aside, P1 draws the usual five).
    assert_eq!(sim.g.pc(P0).hand.len(), 7);
    assert_eq!(sim.g.pc(P1).hand.len(), 5);
}

#[test]
fn paels_eye_asks_an_extra_turn_for_its_owner_only() {
    let mut sim = coop("MPRB5", None, &[RelicId::PaelsEye]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    assert!(hook::should_take_extra_turn(&sim.g, P0));
    assert!(!hook::should_take_extra_turn(&sim.g, P1));
    // A teammate's card does not count as the owner playing one.
    play_any(&mut sim, P1);
    assert!(hook::should_take_extra_turn(&sim.g, P0));
    play_any(&mut sim, P0);
    assert!(!hook::should_take_extra_turn(&sim.g, P0));
}

#[test]
fn whispering_earring_plays_its_owners_hand_only() {
    let deck = vec![(CardId::DefendIronclad, 0); 10];
    let mut sim = coop("MPRB6", Some(deck), &[RelicId::WhisperingEarring]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    // Turn 1: the owner's Defends are auto-played (energy spent), the teammate's hand is untouched.
    assert!(sim.g.pc(P0).hand.len() < 5, "P0's hand was auto-played");
    assert_eq!(sim.g.pc(P1).hand.len(), 5);
    assert_eq!(sim.g.pc(P1).energy, 3);
    assert!(sim.g.creature(P0.creature()).block > 0);
    assert_eq!(sim.g.creature(P1.creature()).block, 0);
}

#[test]
fn whispering_earring_aims_any_ally_cards_at_a_teammate() {
    // BelieveInYou (multiplayer only, AnyAlly): its auto-play targets the living teammate.
    let deck = vec![(CardId::BelieveInYou, 0); 10];
    let mut sim = coop("MPRB15", Some(deck), &[RelicId::WhisperingEarring]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let targets: Vec<Option<CreatureId>> = sim.g.card_plays_finished().map(|(_, play)| play.target).collect();
    assert!(!targets.is_empty());
    assert!(targets.iter().all(|t| *t == Some(P1.creature())), "{targets:?}");
}

// ------------------------------------------------------------------ card-owner filters

#[test]
fn card_counters_only_count_their_owners_cards() {
    let mut sim = coop("MPRB7", None, &[RelicId::VelvetChoker, RelicId::DiamondDiadem, RelicId::IronClub]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    play_any(&mut sim, P1);
    play_any(&mut sim, P1);
    for id in [RelicId::VelvetChoker, RelicId::DiamondDiadem, RelicId::IronClub] {
        assert_eq!(relic_state(&sim, P0, id)[0], 0, "{id:?} ignores the teammate's cards");
    }
    play_any(&mut sim, P0);
    for id in [RelicId::VelvetChoker, RelicId::DiamondDiadem, RelicId::IronClub] {
        assert_eq!(relic_state(&sim, P0, id)[0], 1, "{id:?} counts its owner's card");
    }
}

#[test]
fn velvet_choker_never_stops_a_teammates_card() {
    let mut sim = coop("MPRB8", None, &[RelicId::VelvetChoker]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let me = sim.g.get_relic_of(P0, RelicId::VelvetChoker).unwrap();
    sim.g.player_mut(P0).relics.iter_mut().find(|r| r.uid == me).unwrap().state[0] = 6;
    let c0 = sim.g.pc(P0).hand[0];
    let c1 = sim.g.pc(P1).hand[0];
    assert!(hook::should_play(&sim.g, c0, AutoPlayType::None).is_err());
    assert!(hook::should_play(&sim.g, c1, AutoPlayType::None).is_ok());
}

#[test]
fn per_card_modifiers_only_touch_their_owners_cards() {
    let deck = vec![(CardId::Inflame, 0); 5];
    let mut a = SandboxSpec::new("MPRB9", CharacterId::Ironclad);
    a.deck = Some(deck.clone());
    a.relics = Some(vec![RelicId::ThrowingAxe, RelicId::SpikedGauntlets, RelicId::BrilliantScarf]);
    let mut b = SandboxSpec::new("MPRB9", CharacterId::Ironclad);
    b.deck = Some(deck);
    b.relics = Some(Vec::new());
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::NibbitsWeak));
    let c0 = sim.g.pc(P0).hand[0];
    let c1 = sim.g.pc(P1).hand[0];
    // ThrowingAxe: the owner's first card is played twice.
    assert_eq!(hook::modify_card_play_count(&sim.g, c0, 1, None).0, 2);
    assert_eq!(hook::modify_card_play_count(&sim.g, c1, 1, None).0, 1);
    // SpikedGauntlets: the owner's powers cost 1 more.
    assert_eq!(sts2::core::card::cost(&sim.g, c0), sts2::core::card::cost(&sim.g, c1) + 1);
    // BrilliantScarf: the owner's 5th card is free; a teammate's card never is.
    let me = sim.g.get_relic_of(P0, RelicId::BrilliantScarf).unwrap();
    sim.g.player_mut(P0).relics.iter_mut().find(|r| r.uid == me).unwrap().state[0] = 4;
    assert_eq!(sts2::core::card::cost(&sim.g, c0), 0);
    assert_eq!(sts2::core::card::cost(&sim.g, c1), 1);
}

#[test]
fn deck_relics_react_to_their_owners_deck_only() {
    // DarkstonePeriapt: +6 max HP per curse added to its owner's deck.
    let mut sim = coop("MPRB10", None, &[RelicId::DarkstonePeriapt]);
    let (m0, m1) = (sim.g.creature(P0.creature()).max_hp, sim.g.creature(P1.creature()).max_hp);
    sim.with_cx(|cx| sts2::core::prelude::CardPileCmd::add_curse_to_deck(cx, P1, CardId::Doubt).map(|_| ()));
    assert_eq!(sim.g.creature(P0.creature()).max_hp, m0);
    sim.with_cx(|cx| sts2::core::prelude::CardPileCmd::add_curse_to_deck(cx, P0, CardId::Doubt).map(|_| ()));
    assert_eq!(sim.g.creature(P0.creature()).max_hp, m0 + 6);
    assert_eq!(sim.g.creature(P1.creature()).max_hp, m1);
}

#[test]
fn obtaining_a_deck_relic_changes_the_obtainers_deck() {
    // SilkenTress takes its owner's gold, PandorasBox transforms its owner's Strikes and Defends.
    let mut sim = coop("MPRB11", None, &[]);
    sim.g.player_mut(P0).gold = 50;
    sim.g.player_mut(P1).gold = 80;
    sim.with_cx(|cx| RelicCmd::obtain(cx, P1, RelicId::SilkenTress).map(|_| ()));
    assert_eq!(sim.g.player(P1).gold, 0);
    assert_eq!(sim.g.player(P0).gold, 50);
    let before0 = ids(&sim, &sim.g.player(P0).deck.clone());
    sim.with_cx(|cx| RelicCmd::obtain(cx, P1, RelicId::PandorasBox).map(|_| ()));
    assert_eq!(ids(&sim, &sim.g.player(P0).deck.clone()), before0);
    assert!(sim.g.player(P1).deck.iter().all(|c| !sim.g.card(*c).is_basic_strike_or_defend()));
}

// ------------------------------------------------------------------ player counts

#[test]
fn single_player_only_and_multiplayer_only_relics_follow_the_player_count() {
    sts2::init();
    let solo = Sim::sandbox(&SandboxSpec::new("MPRB12", CharacterId::Ironclad));
    let duo = coop("MPRB12", None, &[]);
    for id in [RelicId::SilverCrucible, RelicId::WingedBoots] {
        assert!(relic_b(id).is_allowed(&solo.g), "{id:?} in single player");
        assert!(!relic_b(id).is_allowed(&duo.g), "{id:?} in co-op");
    }
    assert!(!relic_b(RelicId::MassiveScroll).is_allowed(&solo.g));
    assert!(relic_b(RelicId::MassiveScroll).is_allowed(&duo.g));
    assert!(relic_b(RelicId::MassiveScroll).is_allowed_at_neow(&duo.g));
}

/// A two-player run (Ironclad, Silent) advanced past Neow to the map.
fn coop_run(seed: &str) -> Sim {
    sts2::init();
    let mut sim = Sim::new_coop_run(seed, &[CharacterId::Ironclad, CharacterId::Silent], 0);
    let mut steps = 0;
    while sim.context() != Context::Map {
        let who = sim.acting_players()[0];
        let a = sim.legal_actions_for(who)[0];
        sim.step_as(who, a);
        steps += 1;
        assert!(steps < 200, "stuck before the map: {:?}", sim.context());
    }
    sim
}

#[test]
fn massive_scroll_offers_its_owner_three_multiplayer_only_cards() {
    let mut sim = coop_run("MPRB13");
    sim.debug_offer_rewards(vec![Reward::relic(RelicId::MassiveScroll)]);
    let (req, _) = sim.pending_choice().expect("the rewards screen");
    assert_eq!(req.player, P0);
    sim.step_as(P0, Action::Select { idx: 0 });
    assert!(sim.g.has_relic_of(P0, RelicId::MassiveScroll));
    let (req, _) = sim.pending_choice().expect("a card choice");
    assert_eq!(req.player, P0);
    assert_eq!(req.cards.len(), 3);
    let offered: Vec<CardId> = ids(&sim, &req.cards);
    for c in &offered {
        assert_eq!(c.def().mp, MpConstraint::MultiplayerOnly, "{c:?}");
        assert!(matches!(c.def().pool, Some(CardPoolId::ColorlessCardPool) | Some(CardPoolId::IroncladCardPool)), "{c:?} from the owner's or the colorless pool");
    }
    let picked = offered[0];
    let n = sim.g.player(P0).deck.len();
    let n1 = sim.g.player(P1).deck.len();
    sim.step_as(P0, Action::Select { idx: 0 });
    assert_eq!(sim.g.player(P0).deck.len(), n + 1);
    assert_eq!(sim.g.card(*sim.g.player(P0).deck.last().unwrap()).id, picked);
    assert_eq!(sim.g.player(P1).deck.len(), n1);
}

#[test]
fn paels_wing_sacrifices_count_on_the_holders_relic() {
    let mut sim = coop_run("MPRB14");
    sim.with_cx(|cx| RelicCmd::obtain(cx, P1, RelicId::PaelsWing).map(|_| ()));
    let Reward::Card(mut reward) = Reward::cards(CardCreationOptions::for_room(&sim.g, P1, RoomType::Monster), 3) else { unreachable!() };
    let relics0 = sim.g.player(P0).relics.len();
    let relics1 = sim.g.player(P1).relics.len();
    sim.with_cx(|cx| relic_b(RelicId::PaelsWing).on_card_reward_alternative(cx, &mut reward));
    sim.with_cx(|cx| relic_b(RelicId::PaelsWing).on_card_reward_alternative(cx, &mut reward));
    assert_eq!(relic_state(&sim, P1, RelicId::PaelsWing)[0], 2);
    // The second sacrifice gives the holder a relic from their own bag.
    assert_eq!(sim.g.player(P1).relics.len(), relics1 + 1);
    assert_eq!(sim.g.player(P0).relics.len(), relics0);
}
