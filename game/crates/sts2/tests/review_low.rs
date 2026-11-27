//! Regression tests for the LOW findings of the engine review (`port/review/core-*.md`).
//! Most of these states cannot be reached by current content, so several tests drive the
//! engine directly.
#![allow(unused_imports)]

use sts2::core::state::PlayerId;
use sts2::core::api::{add_potion_silently, Action, Context, SandboxCombat, SandboxSpec, Sim};
use sts2::core::dotnet::Dec;
use sts2::core::exec::{ChoiceItem, SelectKind};
use sts2::core::gen::{CardId, CharacterId, EnchantmentId, EventId, MonsterId, OrbId, PotionId, PowerId, RelicId};
use sts2::core::state::{CardUid, CreatureId};

fn sandbox(seed: &str, character: CharacterId, deck: &[(CardId, u8)], relics: &[RelicId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, character);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(relics.to_vec());
    Sim::sandbox(&spec)
}

/// `OrbQueue.BeforeTurnEnd` iterates `Orbs.ToList()` and triggers each orb object, queued or not:
/// an orb removed by an earlier trigger of the same loop still fires its passive.
#[test]
fn orb_removed_during_the_orb_loop_still_fires_its_passive() {
    use sts2::core::orbs;
    let mut sim = sandbox("ORBLOOP", CharacterId::Defect, &[(CardId::StrikeDefect, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    sim.with_cx(|cx| {
        orbs::channel(cx, PlayerId::P0, OrbId::FrostOrb)?;
        orbs::channel(cx, PlayerId::P0, OrbId::GlassOrb)
    });
    let enemy = sim.g.combat().enemies[0];
    let hp = sim.g.creature(enemy).hp;
    let snapshot = sim.g.combat().pcs[0].orbs.clone();
    // Both orbs leave the queue after the snapshot was taken (what `RemoveSlots` or an evoke
    // from inside an earlier orb's trigger would do).
    sim.g.combat_mut().pcs[0].orbs.clear();
    sim.with_cx(|cx| orbs::trigger_snapshot(cx, &snapshot, false));
    assert_eq!(sim.g.creature(CreatureId::PLAYER).block, 2, "Frost passive");
    assert_eq!(sim.g.creature(enemy).hp, hp - 4, "Glass passive");
    assert!(sim.g.combat().pcs[0].orbs.is_empty());
}

/// `CombatManager.StartTurn` passes the `creaturesStartingTurn` list it captured at its top to
/// `Hook.AfterSideTurnStart`: a creature that joined the side later in `StartTurn` is not a
/// participant, so its Plating does not tick this turn.
#[test]
fn after_side_turn_start_uses_the_start_turn_snapshot() {
    use sts2::core::cmd::power;
    use sts2::core::combat;
    use sts2::core::types::CombatSide;
    let mut sim = sandbox("PARTICIPANTS", CharacterId::Ironclad, &[(CardId::StrikeIronclad, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy]));
    let (old, joined) = (sim.g.combat().enemies[0], sim.g.combat().enemies[1]);
    sim.with_cx(|cx| {
        power::apply(cx, PowerId::PlatingPower, old, Dec::from_i32(5), None, None)?;
        power::apply(cx, PowerId::PlatingPower, joined, Dec::from_i32(5), None, None)?;
        // The enemy side's second turn; `joined` was added after the snapshot was taken.
        cx.combat_mut().side = CombatSide::Enemy;
        cx.combat_mut().round = 2;
        combat::rest_of_start_turn(cx, &[old])
    });
    assert_eq!(sim.g.power_amount(old, PowerId::PlatingPower), 4);
    assert_eq!(sim.g.power_amount(joined, PowerId::PlatingPower), 5);
}

/// `CombatManager.AddCreature` re-sorts the enemies whenever `SlotName != null`; a name that is
/// not in `Encounter.Slots` (the `""` of `GetNextSlot` with every slot taken) has sort key -1 and
/// moves to the front. A creature without a slot name stays where it was appended.
#[test]
fn enemy_with_an_unlisted_slot_name_sorts_to_the_front() {
    use sts2::core::cmd::creature;
    use sts2::core::combat;
    use sts2::core::gen::EncounterId;
    let mut sim = sandbox("SLOTS", CharacterId::Ironclad, &[(CardId::StrikeIronclad, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Encounter(EncounterId::DecimillipedeElite));
    let before = sim.g.combat().enemies.clone();
    assert_eq!(before.len(), 3);
    assert_eq!(combat::next_free_slot(&sim.g), "");
    let no_name = sim.with_cx(|cx| creature::add(cx, MonsterId::BigDummy, None));
    assert_eq!(sim.g.combat().enemies, [before[0], before[1], before[2], no_name]);
    let unlisted = sim.with_cx(|cx| {
        let slot = combat::next_free_slot(cx.g);
        creature::add(cx, MonsterId::BigDummy, Some(slot))
    });
    // `List.Sort` on keys [0, 1, 2, -1, -1]: both key -1 creatures precede the segments.
    let enemies = &sim.g.combat().enemies;
    assert_eq!(enemies.len(), 5);
    assert!(enemies[..2].contains(&unlisted) && enemies[..2].contains(&no_name), "{enemies:?}");
    assert_eq!(enemies[2..], before[..]);
}

/// core-cards L2: C# creates the replacement of a deck card transformed during combat through the
/// combat state (`CardScope`), which there only changes which `_allCards` list holds it. The card
/// goes into the deck and must outlive the combat.
#[test]
fn deck_card_transformed_during_combat_survives_the_combat() {
    use sts2::core::cmd::card as card_cmd;
    use sts2::core::factory;
    use sts2::core::state::Stream;
    use sts2::core::types::PileType;
    let mut sim = sandbox("DECKTRANSFORM", CharacterId::Ironclad, &[(CardId::StrikeIronclad, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let original = sim.g.players[0].deck[2];
    assert_eq!(sim.g.card(original).pile, PileType::Deck);
    let replacement = sim.with_cx(|cx| {
        let mut rng = cx.rngs[Stream::Niche as usize].clone();
        let replacement = factory::create_random_card_for_transform(cx.g, original, false, &mut rng);
        card_cmd::transform(cx, original, replacement)?;
        Ok(replacement)
    });
    // `pile.AddInternal(replacement)`: a deck replacement goes to the end of the deck.
    assert_eq!(sim.g.players[0].deck.last(), Some(&replacement));
    assert!(!sim.g.combat().all_cards.contains(&replacement));
    sim.end_combat();
    let card = sim.g.card(replacement);
    assert!(card.live && !card.removed);
    assert_eq!(card.pile, PileType::Deck);
    assert_ne!(card.id, CardId::StrikeIronclad);
}

/// core-dispatch #4: a listener snapshot holds card objects in C#, so a card removed during a
/// dispatch is skipped even when its arena slot has been given to a new card in the meantime.
#[test]
fn listener_snapshot_does_not_revive_a_reused_card_slot() {
    use sts2::core::cmd::card_pile;
    use sts2::core::hooks::{still_listening, still_listening_at};
    use sts2::core::state::ModelRef;
    use sts2::core::run;
    let mut sim = sandbox("SLOTREUSE", CharacterId::Ironclad, &[(CardId::StrikeIronclad, 0); 5], &[]);
    let (kept, removed) = (sim.g.players[0].deck[0], sim.g.players[0].deck[3]);
    // A dispatch snapshots its listeners here...
    let epoch = sim.g.reused_cards.0.len() as u32;
    assert!(still_listening_at(&sim.g, ModelRef::Card(removed), epoch));
    // ...one of them removes a deck card and creates another, which takes over the arena slot.
    let created = sim.with_cx(|cx| {
        card_pile::remove_from_deck(cx, &[removed])?;
        Ok(run::create_card(cx.g, PlayerId::P0, CardId::DefendIronclad))
    });
    assert_eq!(created, removed, "the freed slot is reused");
    // Looking only at the slot, the snapshot entry seems alive again; with the snapshot's serial it is not.
    assert!(still_listening(&sim.g, ModelRef::Card(removed)));
    assert!(!still_listening_at(&sim.g, ModelRef::Card(removed), epoch));
    assert!(!still_listening_at(&sim.g, ModelRef::Enchantment(removed), epoch));
    assert!(still_listening_at(&sim.g, ModelRef::Card(kept), epoch));
    // A snapshot taken now does contain the new card.
    assert!(still_listening_at(&sim.g, ModelRef::Card(created), sim.g.reused_cards.0.len() as u32));
    // The log is bookkeeping: it does not take part in state identity.
    let mut other = sim.clone();
    other.g.reused_cards.0.clear();
    assert_eq!(other.state_hash(), sim.state_hash());
}

/// `RelicGrabBag.GetAvailableDeque`: for a rarity that has no deque at all, `GetDeque` hands out
/// a detached empty list; `RefreshRarity` then creates the real deque, but the pull still looks
/// at the detached list and falls through to the next rarity.
#[test]
fn grab_bag_refresh_of_a_rarity_without_a_deque_falls_through() {
    use sts2::core::run::relic_bag::{self, Bag};
    use sts2::core::types::RelicRarity;
    sts2::init();
    let mut sim = Sim::new_run("GRABBAG", CharacterId::Ironclad, 0);
    let commons = |sim: &Sim| sim.g.run().shared_bag.deques.iter().find(|(r, _)| *r == RelicRarity::Common).map(|(_, d)| d.len());
    assert!(sim.g.run().shared_bag.refresh_allowed);
    let original_commons = sim.g.run().shared_bag.original.iter().filter(|r| r.def().rarity == RelicRarity::Common).count();
    assert!(original_commons > 0);

    // The deque exists but is empty: the refresh fills the very list the pull is looking at.
    sim.g.run_mut().shared_bag.deques.iter_mut().find(|(r, _)| *r == RelicRarity::Common).unwrap().1.clear();
    let pulled = relic_bag::pull_from_front(&mut sim.g, Bag::Shared, RelicRarity::Common, &|_, _| true).unwrap();
    assert_eq!(pulled.def().rarity, RelicRarity::Common);

    // No deque for the rarity: the refresh creates one, this pull moves on to Uncommon.
    sim.g.run_mut().shared_bag.deques.retain(|(r, _)| *r != RelicRarity::Common);
    let pulled = relic_bag::pull_from_front(&mut sim.g, Bag::Shared, RelicRarity::Common, &|_, _| true).unwrap();
    assert_eq!(pulled.def().rarity, RelicRarity::Uncommon);
    assert_eq!(commons(&sim), Some(original_commons), "RefreshRarity did run");
    // The next pull finds the refreshed deque.
    let pulled = relic_bag::pull_from_front(&mut sim.g, Bag::Shared, RelicRarity::Common, &|_, _| true).unwrap();
    assert_eq!(pulled.def().rarity, RelicRarity::Common);
}

fn at_map(seed: &str) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, CharacterId::Ironclad, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim.g.players[0].relics.clear();
    for p in sim.g.players[0].potions.iter_mut() {
        *p = None;
    }
    sim
}

/// core-run L5: outside combat the belt stays usable under a card-selection overlay opened from
/// a room screen (`NPotionPopup.RefreshButtons`: an `AnyTime` potion's Use and every potion's
/// Discard are enabled whatever `InACardSelectScreen` says). In combat a card selection still
/// offers no belt actions.
#[test]
fn potion_belt_is_usable_under_a_selection_overlay_outside_combat() {
    use sts2::core::map::MapPointType;
    use sts2::core::run;
    use sts2::core::run::shop::ShopEntryInfo;
    use sts2::core::run::types::Reward;
    let mut sim = at_map("BELTNESTED");
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::BloodPotion));
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::BlockPotion));
    sim.g.creatures[0].hp = 10;
    let deck = sim.g.players[0].deck.len();
    // Empty Cage: its pickup opens a deck selection (remove two cards) over the rewards screen.
    sim.debug_offer_rewards(vec![Reward::relic(RelicId::EmptyCage)]);
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckForRemoval));
    let legal = sim.legal_actions().to_vec();
    let drink = legal.iter().copied().find(|a| matches!(a, Action::UsePotion { slot: 0, .. })).expect("Blood Potion is usable");
    assert!(!legal.iter().any(|a| matches!(a, Action::UsePotion { slot: 1, .. })), "Block Potion is combat only");
    assert!(legal.contains(&Action::DiscardPotion { slot: 0 }) && legal.contains(&Action::DiscardPotion { slot: 1 }));
    sim.step(drink);
    assert_eq!(sim.g.creatures[0].hp, 10 + 16, "20% of 80 max HP");
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckForRemoval), "the selection is still open");
    // Once cards are being picked the belt is not offered until the picks are taken back.
    sim.step(Action::Select { idx: 0 });
    assert!(!sim.legal_actions().iter().any(|a| matches!(a, Action::DiscardPotion { .. })));
    sim.step(Action::Deselect { idx: 0 });
    sim.step(Action::DiscardPotion { slot: 1 });
    assert!(sim.g.players[0].potions.iter().all(|p| p.is_none()));
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckForRemoval));
    // The selection still completes.
    sim.step(Action::Select { idx: 0 });
    sim.step(Action::Select { idx: 1 });
    if matches!(sim.context(), Context::Choice(SelectKind::DeckForRemoval)) {
        sim.step(Action::Confirm);
    }
    assert_eq!(sim.g.players[0].deck.len(), deck - 2);
    assert!(sim.g.players[0].relics.iter().any(|r| r.id == RelicId::EmptyCage));
    while sim.context() != Context::Map {
        sim.step(Action::Skip);
    }

    // A Foul Potion is thrown at the merchant, who is behind the card-removal overlay: it can be
    // discarded there but not thrown.
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::FoulPotion));
    sim.g.players[0].gold = 999;
    let next = run::travelable_coords(&sim.g);
    {
        let map = sim.g.run_mut().map.as_mut().unwrap();
        for c in &next {
            let p = map.get_point(c.col, c.row).unwrap();
            map.points[p as usize].ty = MapPointType::Shop;
        }
    }
    sim.step(Action::Travel { col: next[0].col as i8, row: next[0].row as i8 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
    assert!(sim.legal_actions().iter().any(|a| matches!(a, Action::UsePotion { .. })), "thrown from the shop screen");
    let removal = sim.pending_choice().unwrap().0.items.iter().position(|i| matches!(i, ChoiceItem::ShopEntry { entry: ShopEntryInfo::CardRemoval, .. })).expect("card removal entry");
    sim.step(Action::Select { idx: removal as u16 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckForRemoval));
    let legal = sim.legal_actions().to_vec();
    assert!(!legal.iter().any(|a| matches!(a, Action::UsePotion { .. })));
    assert!(legal.contains(&Action::DiscardPotion { slot: 0 }));

    // In combat a card selection offers no belt actions.
    let mut sim = sandbox("BELTCOMBAT", CharacterId::Ironclad, &[(CardId::StrikeIronclad, 0); 5], &[]);
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::Ashwater));
    assert!(add_potion_silently(&mut sim.g, PlayerId::P0, PotionId::BloodPotion));
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let ashwater = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { slot: 0, .. })).unwrap();
    sim.step(ashwater);
    assert!(matches!(sim.context(), Context::Choice(_)));
    assert!(!sim.legal_actions().iter().any(|a| matches!(a, Action::UsePotion { .. } | Action::DiscardPotion { .. })));
}

/// `Hook.AfterTurnEnd` gives each listener its own choice context and awaits them together
/// (`Task.WhenAll`): a listener that stops at a choice does not hold up the ones after it.
/// Dark Embrace's turn-end draw shuffles, Stratagem asks for a card; Rage, a later listener of
/// the same pass, is already gone while the pick is open.
#[test]
fn turn_end_listeners_after_a_choosing_one_run_before_its_choice_is_answered() {
    use sts2::core::cmd::power;
    let mut sim = sandbox("JOINED", CharacterId::Ironclad, &[(CardId::DefendIronclad, 0); 5], &[]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    assert!(sim.g.combat().pcs[0].draw.is_empty(), "the whole deck is in hand");
    sim.with_cx(|cx| {
        let p = CreatureId::PLAYER;
        power::apply(cx, PowerId::DarkEmbracePower, p, Dec::from_i32(1), None, None)?;
        power::apply(cx, PowerId::StratagemPower, p, Dec::from_i32(1), None, None)?;
        power::apply(cx, PowerId::RagePower, p, Dec::from_i32(3), None, None)?;
        // One ethereal card was exhausted this turn.
        let de = cx.creature(p).powers.iter().copied().find(|u| cx.combat().powers[u.idx()].id == PowerId::DarkEmbracePower).expect("Dark Embrace");
        cx.combat_mut().powers[de.idx()].data[0] = 1;
        Ok(())
    });
    sim.step(Action::EndTurn);
    assert_eq!(sim.context(), Context::Choice(SelectKind::CombatPile));
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 5, "the flushed hand was shuffled into the draw pile");
    assert!(!sim.g.has_power(CreatureId::PLAYER, PowerId::RagePower), "Rage ended its turn ahead of the pick");
    let mut loaded = Sim::from_bytes(&sim.to_bytes()).expect("load");
    for s in [&mut sim, &mut loaded] {
        s.step(Action::Select { idx: 0 });
        if s.context() != Context::CombatPlay {
            s.step(Action::Confirm);
        }
        assert_eq!(s.context(), Context::CombatPlay);
        assert!(!s.g.has_power(CreatureId::PLAYER, PowerId::RagePower));
        // Only five cards exist: the pick, Dark Embrace's draw and the next turn's draw take them all.
        assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    }
    assert_eq!(sim.state_hash(), loaded.state_hash());
}

/// The original pauses the action executor from `Hook.BeforeCombatStart` until the first play
/// phase, so a hook action queued by an `AfterDeath` listener in between starts only then.
/// No content has Stratagem by the first turn: the state is arranged and the first turn run again.
/// Festive Popper kills an enemy after the hand is drawn, Gremlin Horn's draw shuffles, Stratagem
/// asks; the pick is shown once the turn has reached its play phase.
#[test]
fn death_hook_choice_in_the_first_turn_waits_for_the_play_phase() {
    use sts2::core::cmd::card_pile;
    use sts2::core::cmd::power;
    use sts2::core::types::PileType;
    use sts2::TurnPhase;
    let mut sim = sandbox("FIRSTTURN", CharacterId::Ironclad, &[(CardId::DefendIronclad, 0); 12], &[RelicId::GremlinHorn, RelicId::FestivePopper]);
    sim.verify_replay = true;
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy, MonsterId::BigDummy]));
    assert_eq!(sim.g.combat().enemies.len(), 2, "Festive Popper does not kill a dummy");
    let victim = sim.g.combat().enemies[0];
    sim.with_cx(|cx| {
        power::apply(cx, PowerId::StratagemPower, CreatureId::PLAYER, Dec::from_i32(1), None, None)?;
        let mut cards = cx.combat().pcs[0].hand.clone();
        cards.extend_from_slice(&cx.combat().pcs[0].draw[..2]);
        for c in cards {
            card_pile::add_to(cx, c, PileType::Discard)?;
        }
        cx.creature_mut(victim).hp = 1;
        Ok(())
    });
    assert_eq!((sim.g.combat().pcs[0].draw.len(), sim.g.combat().pcs[0].discard.len()), (5, 7));
    sim.debug_first_turn();
    assert_eq!(sim.context(), Context::Choice(SelectKind::CombatPile));
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!(req.cards.len(), 7, "the discard pile was shuffled for the horn's draw");
    assert_eq!(sim.g.combat().phase, TurnPhase::Play, "the rest of StartTurn ran ahead of the pick");
    let mut loaded = Sim::from_bytes(&sim.to_bytes()).expect("load");
    for s in [&mut sim, &mut loaded] {
        s.step(Action::Select { idx: 0 });
        if s.context() != Context::CombatPlay {
            s.step(Action::Confirm);
        }
        assert_eq!(s.context(), Context::CombatPlay);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 7, "the hand, the pick and the horn's draw");
        assert_eq!(s.g.combat().pcs[0].draw.len(), 5);
    }
    assert_eq!(sim.state_hash(), loaded.state_hash());
}

/// `Exoskeleton` and `Myte` pick their first move from their slot name, which a plain monster
/// list cannot give: `SandboxCombat::Spawns` borrows the slots of an encounter.
#[test]
fn sandbox_spawns_in_an_encounters_slots_move_like_the_encounter() {
    use sts2::core::api::SandboxSpawn;
    use sts2::core::gen::EncounterId;
    use sts2::core::monster;
    for (layout, id, n) in [(EncounterId::ExoskeletonsNormal, MonsterId::Exoskeleton, 4u8), (EncounterId::MytesNormal, MonsterId::Myte, 2)] {
        let mut by_encounter = sandbox("SLOTS", CharacterId::Ironclad, &[(CardId::DefendIronclad, 0); 5], &[]);
        by_encounter.start_combat(SandboxCombat::Encounter(layout));
        let mut by_spawns = sandbox("SLOTS", CharacterId::Ironclad, &[(CardId::DefendIronclad, 0); 5], &[]);
        by_spawns.start_combat(SandboxCombat::Spawns { layout, spawns: (0..n).map(|i| SandboxSpawn::at(id, i)).collect() });
        assert_eq!(by_spawns.g.combat().encounter, None);
        let (a, b) = (by_encounter.g.combat().enemies.clone(), by_spawns.g.combat().enemies.clone());
        assert_eq!(a.len(), n as usize);
        assert_eq!(b.len(), n as usize);
        let mut first_moves = Vec::new();
        for (&x, &y) in a.iter().zip(&b) {
            assert_eq!(monster::slot_name(&by_spawns.g, y), monster::slot_name(&by_encounter.g, x));
            assert!(monster::slot_name(&by_spawns.g, y).is_some());
            assert_eq!(by_spawns.g.creature(y).monster, by_encounter.g.creature(x).monster, "{id:?}");
            first_moves.push(by_spawns.g.creature(y).monster.as_ref().unwrap().next_move);
        }
        first_moves.dedup();
        assert!(first_moves.len() > 1, "{id:?}: the slots lead to different first moves");
        // The spawned combat is playable and survives a save.
        by_spawns.step(Action::EndTurn);
        let loaded = Sim::from_bytes(&by_spawns.to_bytes()).expect("load");
        assert_eq!(loaded.state_hash(), by_spawns.state_hash());
    }
}
