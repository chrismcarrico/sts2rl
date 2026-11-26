//! Co-op regressions found by playtesting: models that reacted to a teammate (or acted for player 0)
//! where the C# checks the owner.

use sts2::core::prelude::{CreatureCmd, Dec, PowerCmd, ValueProp};
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn spec(c: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId]) -> SandboxSpec {
    let mut s = SandboxSpec::new("MPREG", c);
    if !deck.is_empty() {
        s.deck = Some(deck.to_vec());
    }
    s.relics = Some(relics.to_vec());
    s
}

fn coop(a: SandboxSpec, b: SandboxSpec) -> Sim {
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    sim
}

fn play(sim: &mut Sim, p: PlayerId, id: CardId) {
    let legal = sim.legal_actions_for(p).to_vec();
    let a = legal
        .into_iter()
        .find(|a| matches!(a, Action::PlayCard { hand, .. } if sim.g.card(sim.g.pc(p).hand[*hand as usize]).id == id))
        .unwrap_or_else(|| panic!("{p:?} can play {id:?}"));
    sim.step_as(p, a);
}

fn power(sim: &Sim, c: CreatureId, id: PowerId) -> i32 {
    sim.g.power_amount(c, id)
}

#[test]
fn stars_spent_by_a_teammate_do_not_trigger_mini_regent_galactic_dust_or_child_of_the_stars() {
    let pulse = [(CardId::AstralPulse, 0); 8];
    let mut sim = coop(spec(CharacterId::Regent, &[], &[RelicId::MiniRegent, RelicId::GalacticDust]), spec(CharacterId::Regent, &pulse, &[]));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::ChildOfTheStarsPower, P0.creature(), Dec::from_i32(2), Some(P0.creature()), None).map(|_| ()));
    sim.g.pc_mut(P1).stars = 20;
    for _ in 0..4 {
        play(&mut sim, P1, CardId::AstralPulse);
    }
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 0);
}

#[test]
fn stars_spent_by_the_owner_still_trigger_them() {
    let pulse = [(CardId::AstralPulse, 0); 8];
    let mut sim = coop(spec(CharacterId::Regent, &pulse, &[RelicId::MiniRegent]), spec(CharacterId::Regent, &[], &[]));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::ChildOfTheStarsPower, P0.creature(), Dec::from_i32(2), Some(P0.creature()), None).map(|_| ()));
    sim.g.pc_mut(P0).stars = 20;
    play(&mut sim, P0, CardId::AstralPulse);
    assert!(sim.g.creature(P0.creature()).block > 0);
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 1);
}

#[test]
fn strangle_and_oblivion_ignore_a_teammates_card_plays() {
    let strikes = [(CardId::StrikeIronclad, 0); 8];
    for pw in [PowerId::StranglePower, PowerId::OblivionPower] {
        let mut sim = coop(spec(CharacterId::Silent, &strikes, &[]), spec(CharacterId::Ironclad, &strikes, &[]));
        let e = sim.g.combat().enemies[0];
        sim.with_cx(|cx| PowerCmd::apply(cx, pw, e, Dec::from_i32(3), Some(P0.creature()), None).map(|_| ()));
        let hp = sim.g.creature(e).hp;
        play(&mut sim, P1, CardId::StrikeIronclad);
        assert_eq!(hp - sim.g.creature(e).hp, 6, "{pw:?}: only the Strike's damage");
        assert_eq!(power(&sim, e, PowerId::DoomPower), 0, "{pw:?}");
        // The applier's own play does trigger it.
        let hp = sim.g.creature(e).hp;
        play(&mut sim, P0, CardId::StrikeIronclad);
        assert!(hp - sim.g.creature(e).hp > 6 || power(&sim, e, PowerId::DoomPower) > 0, "{pw:?} triggers on its applier's card");
    }
}

#[test]
fn necro_mastery_ignores_a_teammates_osty() {
    let mut sim = coop(spec(CharacterId::Necrobinder, &[], &[]), SandboxSpec::new("MPREG", CharacterId::Necrobinder));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::NecroMasteryPower, P0.creature(), Dec::from_i32(1), Some(P0.creature()), None).map(|_| ()));
    let e = sim.g.combat().enemies[0];
    let osty = *sim.g.pc(P1).pets.first().expect("P1 starts with Osty");
    let hp = sim.g.creature(e).hp;
    sim.with_cx(|cx| CreatureCmd::damage(cx, &[osty], Dec::from_i32(1), ValueProp::UNPOWERED | ValueProp::UNBLOCKABLE, Some(e), None).map(|_| ()));
    assert_eq!(hp, sim.g.creature(e).hp);
}

#[test]
fn each_osty_protects_its_own_player() {
    let mut sim = coop(SandboxSpec::new("MPREG", CharacterId::Necrobinder), SandboxSpec::new("MPREG", CharacterId::Necrobinder));
    let e = sim.g.combat().enemies[0];
    let (osty0, osty1) = (sim.g.osty_of(P0).expect("osty 0"), sim.g.osty_of(P1).expect("osty 1"));
    let (h0, h1) = (sim.g.creature(osty0).hp, sim.g.creature(osty1).hp);
    let hp1 = sim.g.creature(P1.creature()).hp;
    // An enemy attack on player 1 is taken by player 1's Osty.
    sim.with_cx(|cx| CreatureCmd::damage(cx, &[P1.creature()], Dec::from_i32(1), ValueProp::MOVE, Some(e), None).map(|_| ()));
    assert_eq!(sim.g.creature(P1.creature()).hp, hp1, "player 1 is shielded");
    assert_eq!(sim.g.creature(osty1).hp, h1 - 1, "by their own Osty");
    assert_eq!(sim.g.creature(osty0).hp, h0, "not by player 0's");
}

#[test]
fn kings_courage_thrown_at_a_teammate_forges_for_them() {
    let mut a = spec(CharacterId::Regent, &[], &[]);
    a.potions = vec![PotionId::KingsCourage];
    let mut sim = coop(a, spec(CharacterId::Regent, &[], &[]));
    let throw = sim
        .legal_actions_for(P0)
        .iter()
        .copied()
        .find(|a| matches!(a, Action::UsePotion { target: Some(t), .. } if *t == P1.creature()))
        .expect("King's Courage can be thrown at the teammate");
    sim.step_as(P0, throw);
    let blade = |p: PlayerId| sim.g.pc(p).hand.iter().any(|c| sim.g.card(*c).id == CardId::SovereignBlade);
    assert!(blade(P1), "the target forges");
    assert!(!blade(P0), "the thrower does not");
}

#[test]
fn supermassive_counts_only_its_owners_generated_cards() {
    let a = spec(CharacterId::Regent, &[(CardId::Supermassive, 0); 6], &[]);
    let b = spec(CharacterId::Silent, &[(CardId::BladeDance, 0); 6], &[]);
    let mut sim = coop(a, b);
    let e = sim.g.combat().enemies[0];
    play(&mut sim, P1, CardId::BladeDance);
    let hp = sim.g.creature(e).hp;
    play(&mut sim, P0, CardId::Supermassive);
    assert_eq!(hp - sim.g.creature(e).hp, 5, "the teammate's Shivs do not count");
}

#[test]
fn possess_strength_gives_each_player_back_what_was_taken_from_them() {
    sts2::init();
    // Two enemies: the fight goes on after the possessor dies.
    let mut sim = Sim::sandbox_coop(&[spec(CharacterId::Ironclad, &[], &[]), spec(CharacterId::Silent, &[], &[])]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy]));
    let e = sim.g.combat().enemies[0];
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::PossessStrengthPower, e, Dec::ONE, Some(e), None).map(|_| ()));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::StrengthPower, P1.creature(), Dec::from_i32(-2), Some(e), None).map(|_| ()));
    assert_eq!(power(&sim, P1.creature(), PowerId::StrengthPower), -2);
    sim.with_cx(|cx| CreatureCmd::kill(cx, e, true));
    assert_eq!(power(&sim, P1.creature(), PowerId::StrengthPower), 0, "player 1 gets theirs back");
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 0, "player 0 gets nothing");
}

// ---- round 2

fn play_at(sim: &mut Sim, p: PlayerId, id: CardId, tgt: Option<CreatureId>) {
    let legal = sim.legal_actions_for(p).to_vec();
    let a = legal
        .into_iter()
        .find(|a| matches!(a, Action::PlayCard { hand, target } if sim.g.card(sim.g.pc(p).hand[*hand as usize]).id == id && (tgt.is_none() || *target == tgt)))
        .unwrap_or_else(|| panic!("{p:?} can play {id:?}"));
    sim.step_as(p, a);
}

#[test]
fn cards_generated_for_a_teammate_are_credited_to_the_player_who_played_the_card() {
    sts2::init();
    let d0 = [(CardId::Supermassive, 0); 5];
    let mut d1 = vec![(CardId::GlimpseBeyond, 0), (CardId::Largesse, 0)];
    d1.extend([(CardId::Supermassive, 0); 3]);
    let mut a = spec(CharacterId::Regent, &d0, &[RelicId::Regalite]);
    a.max_hp = Some(200);
    let mut b = spec(CharacterId::Necrobinder, &d1, &[RelicId::Regalite]);
    b.max_hp = Some(200);
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    for p in [P0, P1] {
        sim.g.pc_mut(p).energy = 10;
    }
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::ArsenalPower, P0.creature(), Dec::ONE, Some(P0.creature()), None).map(|_| ()));
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::PillarOfCreationPower, P0.creature(), Dec::from_i32(10), Some(P0.creature()), None).map(|_| ()));
    play_at(&mut sim, P1, CardId::GlimpseBeyond, None);
    play_at(&mut sim, P1, CardId::Largesse, Some(P0.creature()));
    // P1 created 6 Souls (3 per player) and the Largesse card: only P1's Regalite reacts.
    assert_eq!(sim.g.creature(P0.creature()).block, 0);
    assert_eq!(power(&sim, P0.creature(), PowerId::StrengthPower), 0);
    assert_eq!(sim.g.creature(P1.creature()).block, 14);
    let e = sim.g.combat().enemies[0];
    let hp = sim.g.creature(e).hp;
    play_at(&mut sim, P0, CardId::Supermassive, Some(e));
    assert_eq!(hp - sim.g.creature(e).hp, 5, "P0 created nothing");
    let hp = sim.g.creature(e).hp;
    play_at(&mut sim, P1, CardId::Supermassive, Some(e));
    assert_eq!(hp - sim.g.creature(e).hp, 26, "P1 created 7 cards");
}

#[test]
fn a_teammates_attack_context_uses_its_own_vigor() {
    for card in [CardId::EchoingSlash, CardId::Omnislice] {
        let mut a = SandboxSpec::new("VIG", CharacterId::Silent);
        a.relics = Some(vec![]);
        let mut b = SandboxSpec::new("VIG", CharacterId::Silent);
        b.deck = Some(vec![(card, 0); 6]);
        b.relics = Some(vec![]);
        let mut sim = coop(a, b);
        sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::VigorPower, P0.creature(), Dec::from_i32(5), Some(P0.creature()), None).map(|_| ()));
        sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::VigorPower, P1.creature(), Dec::from_i32(3), Some(P1.creature()), None).map(|_| ()));
        play(&mut sim, P1, card);
        assert_eq!(power(&sim, P1.creature(), PowerId::VigorPower), 0, "{card:?}: the attacker's Vigor is spent");
        assert_eq!(power(&sim, P0.creature(), PowerId::VigorPower), 5, "{card:?}: the teammate's is not");
    }
}

/// A two-player run on the map after Neow.
fn coop_run_on_map(seed: &str) -> Sim {
    sts2::init();
    let mut sim = Sim::new_coop_run(seed, &[CharacterId::Ironclad, CharacterId::Silent], 0);
    while sim.context() != Context::Map {
        let who = sim.default_actor();
        let a = sim.legal_actions_for(who)[0];
        sim.step_as(who, a);
    }
    sim
}

#[test]
fn trial_double_down_kills_only_the_chooser_in_co_op() {
    let mut sim = coop_run_on_map("TRIALMP");
    sim.debug_enter_event(EventId::Trial);
    let (req, _) = sim.pending_choice().expect("Trial's first page");
    assert_eq!(req.player, P0);
    sim.step_as(P0, Action::Select { idx: 1 }); // Reject
    sim.step_as(P0, Action::Select { idx: 1 }); // Double Down
    assert!(sim.g.is_dead(P0.creature()));
    assert!(!sim.g.lost, "the party goes on");
    assert!(sim.g.is_alive(P1.creature()));
    assert!(!matches!(sim.context(), Context::RunOver { .. }));
}

#[test]
fn a_shared_event_is_run_by_the_first_living_player() {
    let mut sim = coop_run_on_map("SHAREDMP");
    sim.g.creatures[0].hp = 0;
    sim.debug_enter_event(EventId::JungleMazeAdventure);
    let (req, _) = sim.pending_choice().expect("the event is not skipped");
    assert_eq!(req.player, P1);
}

#[test]
fn shop_potions_cannot_be_bought_with_a_full_belt() {
    use sts2::core::exec::ChoiceItem;
    use sts2::core::map::MapPointType;
    use sts2::core::prelude::ShopEntryInfo;
    sts2::init();
    let mut sim = Sim::new_run("SHB", CharacterId::Ironclad, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim.g.players[0].gold = 500;
    let coords = sts2::core::run::travelable_coords(&sim.g);
    {
        let m = sim.g.run_mut().map.as_mut().unwrap();
        for c in &coords {
            let p = m.get_point(c.col, c.row).unwrap();
            m.points[p as usize].ty = MapPointType::Shop;
        }
    }
    sim.step(Action::Travel { col: coords[0].col as i8, row: coords[0].row as i8 });
    let potion_entries = |sim: &Sim| -> Vec<(u16, bool)> {
        let (req, _) = sim.pending_choice().expect("shop");
        req.items.iter().enumerate().filter_map(|(k, i)| match i {
            ChoiceItem::ShopEntry { entry: ShopEntryInfo::Potion(_), affordable, .. } => Some((k as u16, *affordable)),
            _ => None,
        }).collect()
    };
    assert!(potion_entries(&sim).iter().all(|(_, ok)| *ok), "buyable with free slots");
    while sim.debug_give_potion(PotionId::BloodPotion) {}
    let entries = potion_entries(&sim);
    assert!(!entries.is_empty());
    let legal = sim.legal_actions().to_vec();
    for (k, ok) in entries {
        assert!(!ok, "a full belt makes potions unbuyable");
        assert!(!legal.contains(&Action::Select { idx: k }));
    }
    // Discarding a potion makes them buyable again.
    sim.step(Action::DiscardPotion { slot: 0 });
    assert!(potion_entries(&sim).iter().all(|(_, ok)| *ok));
}

// ---- round 3

#[test]
fn improvement_upgrades_its_owners_deck() {
    sts2::init();
    for owner in [P0, P1] {
        let mut a = SandboxSpec::new("IMP", CharacterId::Ironclad);
        a.relics = Some(vec![]);
        let mut b = SandboxSpec::new("IMP", CharacterId::Ironclad);
        b.relics = Some(vec![]);
        let mut sim = Sim::sandbox_coop(&[a, b]);
        sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::OneHpMonster]));
        sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::ImprovementPower, owner.creature(), Dec::from_i32(2), None, None).map(|_| ()));
        // The fight is won by a Strike; the power acts at the end of combat.
        play(&mut sim, P0, CardId::StrikeIronclad);
        assert!(sim.g.combat.as_deref().is_none_or(|c| c.ended), "{:?}", sim.context());
        let upgraded = |p: PlayerId| sim.g.player(p).deck.iter().filter(|c| sim.g.card(**c).upgrade > 0).count();
        let other = if owner == P0 { P1 } else { P0 };
        assert_eq!(upgraded(owner), 2, "{owner:?} owns the power");
        assert_eq!(upgraded(other), 0);
    }
}

// ---- round 4

/// The colorless cards Spectrum Shift puts in its owner's hand at the start of a turn.
fn spectrum_shift_cards(players: usize) -> Vec<CardId> {
    sts2::init();
    let specs: Vec<SandboxSpec> = (0..players)
        .map(|_| {
            let mut s = SandboxSpec::new("SPEC", CharacterId::Regent);
            s.relics = Some(vec![]);
            s.max_hp = Some(999);
            s
        })
        .collect();
    let mut sim = Sim::sandbox_coop(&specs);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    // More than the pool holds: every allowed card is generated once.
    sim.with_cx(|cx| PowerCmd::apply(cx, PowerId::SpectrumShiftPower, P0.creature(), Dec::from_i32(200), None, None).map(|_| ()));
    for p in 0..players {
        sim.step_as(PlayerId(p as u8), Action::EndTurn);
    }
    let pc = sim.g.pc(P0);
    pc.hand.iter().chain(pc.draw.iter()).chain(pc.discard.iter()).map(|c| sim.g.card(*c).id).collect()
}

#[test]
fn spectrum_shift_offers_multiplayer_only_cards_in_co_op_only() {
    use sts2::core::types::MpConstraint;
    let mp_only = |cards: &[CardId]| cards.iter().filter(|c| c.def().mp == MpConstraint::MultiplayerOnly).count();
    assert!(mp_only(&spectrum_shift_cards(2)) > 0, "co-op: multiplayer-only colorless cards are in the pool");
    assert_eq!(mp_only(&spectrum_shift_cards(1)), 0, "single player: they are not");
}

// ---- round 5

/// A run on the map after Neow: two players (Silent first) or single-player Silent.
fn silent_run_on_map(seed: &str, coop: bool) -> Sim {
    sts2::init();
    let mut sim = if coop { Sim::new_coop_run(seed, &[CharacterId::Silent, CharacterId::Ironclad], 0) } else { Sim::new_run(seed, CharacterId::Silent, 0) };
    while sim.context() != Context::Map {
        let who = sim.default_actor();
        let a = sim.legal_actions_for(who)[0];
        sim.step_as(who, a);
    }
    sim
}

fn constrained(cards: &[CardId], mp: sts2::core::types::MpConstraint) -> usize {
    cards.iter().filter(|c| c.def().mp == mp).count()
}

/// Every card stocked by `n` freshly made shops of player 0.
fn shop_cards(coop: bool, n: usize) -> Vec<CardId> {
    let mut sim = silent_run_on_map("SHOPMP", coop);
    let mut out = Vec::new();
    for _ in 0..n {
        sim.with_cx(|cx| sts2::core::run::shop::create_inventory(cx, P0));
        let shop = sim.g.run().shops[0].as_ref().unwrap();
        out.extend(shop.character_cards.iter().chain(shop.colorless_cards.iter()).filter_map(|e| e.card).map(|c| sim.g.card(c).id));
    }
    out
}

#[test]
fn shops_follow_the_player_count() {
    use sts2::core::types::MpConstraint::*;
    let co = shop_cards(true, 60);
    assert!(constrained(&co, MultiplayerOnly) > 0, "co-op shops stock multiplayer-only cards");
    assert_eq!(constrained(&co, SingleplayerOnly), 0);
    let sp = shop_cards(false, 60);
    assert_eq!(constrained(&sp, MultiplayerOnly), 0);
    assert!(constrained(&sp, SingleplayerOnly) > 0, "single-player shops stock Well-Laid Plans");
}

/// Every card of `n` Scroll Boxes bundle rolls for player 0.
fn scroll_box_cards(coop: bool, n: usize) -> Vec<CardId> {
    let mut sim = silent_run_on_map("SCROLLMP", coop);
    let mut out = Vec::new();
    for _ in 0..n {
        let mut bundles = Vec::new();
        sim.with_cx(|cx| {
            bundles = sts2_content_relics::scroll_boxes::generate_random_bundles(cx, P0)?;
            Ok(())
        });
        out.extend(bundles.into_iter().flatten());
    }
    out
}

#[test]
fn scroll_boxes_follow_the_player_count() {
    use sts2::core::types::MpConstraint::*;
    let co = scroll_box_cards(true, 150);
    assert!(constrained(&co, MultiplayerOnly) > 0, "co-op bundles can hold Flanking");
    assert_eq!(constrained(&co, SingleplayerOnly), 0, "co-op bundles never hold Well-Laid Plans");
    let sp = scroll_box_cards(false, 150);
    assert_eq!(constrained(&sp, MultiplayerOnly), 0);
    assert!(constrained(&sp, SingleplayerOnly) > 0);
}

/// The extra Power Lasting Candy adds to `n` encounter card rewards of player 0.
fn lasting_candy_powers(coop: bool, n: usize) -> Vec<CardId> {
    use sts2::core::prelude::CardCreationOptions;
    use sts2::core::run::rewards::create_for_reward;
    let mut sim = silent_run_on_map("CANDYMP", coop);
    let mut out = Vec::new();
    sim.with_cx(|cx| {
        let r = sts2::core::cmd::relic::obtain(cx, P0, RelicId::LastingCandy)?;
        cx.relic_mut(r).unwrap().state[sts2_content_relics::lasting_candy::COMBATS_SEEN] = 2;
        Ok(())
    });
    for _ in 0..n {
        let mut cards = Vec::new();
        sim.with_cx(|cx| {
            let options = CardCreationOptions::for_room(cx.g, P0, sts2::core::types::RoomType::Monster);
            cards = create_for_reward(cx, P0, 3, &options)?;
            Ok(())
        });
        assert_eq!(cards.len(), 4, "Lasting Candy adds a card");
        out.push(sim.g.card(cards[3]).id);
    }
    out
}

#[test]
fn lasting_candy_follows_the_player_count() {
    use sts2::core::types::MpConstraint::*;
    // Sneaky is rare: enough rewards to see one.
    let co = lasting_candy_powers(true, 2000);
    assert!(constrained(&co, MultiplayerOnly) > 0, "co-op: Sneaky can be added");
    assert_eq!(constrained(&co, SingleplayerOnly), 0, "co-op: Well-Laid Plans cannot");
    let sp = lasting_candy_powers(false, 2000);
    assert_eq!(constrained(&sp, MultiplayerOnly), 0);
    assert!(constrained(&sp, SingleplayerOnly) > 0);
}

/// A summon after the fight is over (a turn-start effect killed the last enemy before Summon Next
/// Turn's hook ran: seen in a 4-player fuzz run) summons nothing.
#[test]
fn a_summon_after_the_fight_ended_does_nothing() {
    sts2::init();
    let mut a = SandboxSpec::new("OSTY", CharacterId::Necrobinder);
    a.deck = Some(vec![(CardId::StrikeNecrobinder, 0); 5]);
    let b = SandboxSpec::new("OSTY", CharacterId::Ironclad);
    let mut sim = Sim::sandbox_coop(&[a, b]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::OneHpMonster]));
    sim.with_cx(|cx| sts2::core::cmd::osty::summon(cx, P0, Dec::from_i32(5), None).map(|_| ()));
    let osty = sim.g.osty_of(P0).expect("Osty");
    assert!(sim.g.is_alive(osty));
    play(&mut sim, P0, CardId::StrikeNecrobinder);
    assert!(sim.g.combat.as_deref().is_some_and(|c| c.ended), "{:?}", sim.context());
    let mut got = Dec::from_i32(-1);
    sim.with_cx(|cx| {
        got = sts2::core::cmd::osty::summon(cx, P0, Dec::from_i32(5), None)?;
        Ok(())
    });
    assert_eq!(got, Dec::ZERO);
}
