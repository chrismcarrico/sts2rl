//! Engine additions made for the terminal UI: structured cell options, event string vars and
//! display-only log data. None of them may change what the game does.

use sts2::core::state::PlayerId;
use sts2::core::api::{Action, Context, SandboxCombat, SandboxSpec, Sim};
use sts2::core::cmd::{card_select, creature};
use sts2::core::dotnet::Dec;
use sts2::core::exec::{fingerprint, Answer, BoardCell, BoardTool, ChoiceItem, Cx, Exec, Interrupt, LogEvent, SelectKind, VarValue};
use sts2::core::gen::{CardId, CharacterId, EnchantmentId, EventId, MonsterId, OrbId, PotionId, RelicId};
use sts2::core::run::rest::{self, RestOption};
use sts2::core::run::event;
use sts2::core::state::CreatureId;
use sts2::core::view::{self, TextVar};

fn at_map(seed: &str, ch: CharacterId) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, ch, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim
}

#[test]
fn crystal_sphere_offers_cells_as_structured_items() {
    let mut sim = at_map("TUICELL", CharacterId::Ironclad);
    sim.debug_enter_event(EventId::CrystalSphere);
    // String vars are display data next to the numeric ones.
    assert_eq!(event::str_var(&sim.g, "CurseTitle"), Some(CardId::Debt.title()));
    assert!(event::str_var(&sim.g, "NoSuchVar").is_none());
    sim.step(Action::Select { idx: 1 }); // Payment Plan: six divinations
    let mut clicks = 0;
    let mut items_seen = 0;
    while let Some((req, _)) = sim.pending_choice().filter(|(r, _)| r.kind == SelectKind::Options) {
        items_seen += req.board.as_deref().map_or(0, |b| b.cells.iter().filter(|c| matches!(c, BoardCell::Item(_))).count());
        // The page is a plain key; the screen's state is the structured board.
        assert_eq!(req.page.as_deref(), Some("CRYSTAL_SPHERE.minigame"));
        let board = req.board.as_deref().expect("board");
        assert_eq!((board.width, board.height), (11, 11));
        assert_eq!(board.cells.len(), 121);
        assert_eq!(board.divinations_left, 6 - clicks);
        assert_eq!(board.tool, BoardTool::Big);
        // Option 0 switches the tool; every other option is one fogged cell, in column-major order.
        assert!(matches!(req.items[0], ChoiceItem::Text(_)));
        let cells: Vec<(u8, u8)> = req.items[1..]
            .iter()
            .map(|i| match i {
                ChoiceItem::Cell { x, y } => (*x, *y),
                other => panic!("unexpected item {other:?}"),
            })
            .collect();
        assert_eq!(cells.len() + 1, req.option_count as usize);
        assert!(cells.windows(2).all(|w| w[0] < w[1]), "cells are not in cells[x, y] order");
        assert!(cells.iter().all(|(x, y)| *x < 11 && *y < 11));
        // The fog of the board is exactly the offered cells.
        let fog = board.cells.iter().filter(|c| **c == BoardCell::Hidden).count();
        assert_eq!(fog, cells.len());
        assert!(cells.iter().all(|(x, y)| board.cell(*x as usize, *y as usize) == Some(BoardCell::Hidden)));
        assert_eq!(board.cell(11, 0), None);
        if clicks > 0 {
            assert!(board.cells.iter().any(|c| *c != BoardCell::Hidden), "nothing was uncovered");
        }
        let idx = req.items.len() as u16 / 2;
        sim.step(Action::Select { idx });
        clicks += 1;
        assert!(clicks <= 6, "the minigame does not end");
    }
    assert_eq!(clicks, 6);
    let _ = items_seen;
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    // No other kind of request carries a board.
    assert!(sim.pending_choice().unwrap().0.board.is_none());
}

#[test]
fn string_vars_do_not_change_the_game() {
    // Setting a string var touches nothing but the var list.
    let mut sim = at_map("TUISTR", CharacterId::Silent);
    sim.debug_enter_event(EventId::CrystalSphere);
    let mut other = sim.clone();
    other.with_cx(|cx| {
        event::set_str_var(cx.g, "Extra", "text");
        event::set_str_var(cx.g, "Extra", "@events:CRYSTAL_SPHERE.title");
        Ok(())
    });
    assert_eq!(event::str_var(&other.g, "Extra"), Some("@events:CRYSTAL_SPHERE.title"));
    let ev = |s: &Sim| s.g.run().event.clone().unwrap();
    let (mut a, b) = (ev(&other), ev(&sim));
    a.str_vars.retain(|(k, _)| k != "Extra");
    assert_eq!(a, b);
    // Saves carry them.
    let loaded = Sim::from_bytes(&other.to_bytes()).unwrap();
    assert_eq!(event::str_var(&loaded.g, "Extra"), Some("@events:CRYSTAL_SPHERE.title"));
    assert_eq!(loaded.state_hash(), other.state_hash());
}

#[test]
fn log_names_creatures_and_orbs() {
    sts2::init();
    let mut spec = SandboxSpec::new("TUILOG", CharacterId::Defect);
    spec.deck = Some(vec![(CardId::Zap, 0); 5]);
    let mut sim = Sim::sandbox(&spec);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    let enemy = sim.g.combat().enemies[0];
    let ev = sim.drain_events();
    // Creatures that are added through `CreatureCmd.Add` say what they are.
    for e in &ev {
        if let LogEvent::CreatureAdded { creature, monster } = e {
            assert_eq!(*monster, sim.g.creature(*creature).monster_id());
            if *creature == enemy {
                assert_eq!(*monster, Some(MonsterId::BigDummy));
            }
        }
    }
    let slots = sim.g.combat().pcs[0].orb_capacity as usize;
    assert!(slots >= 1);
    let before = sim.g.combat().pcs[0].orbs.len();
    for _ in 0..slots - before + 1 {
        let a = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::PlayCard { .. })).expect("a playable Zap");
        sim.step(a);
    }
    let ev = sim.drain_events();
    let channeled = ev.iter().filter(|e| matches!(e, LogEvent::OrbChanneled { orb: OrbId::LightningOrb })).count();
    assert_eq!(channeled, slots - before + 1);
    // The last Zap found the slots full: the first orb was evoked to make room.
    assert!(ev.iter().any(|e| matches!(e, LogEvent::OrbEvoked { .. })), "{ev:?}");
}

fn option_texts(sim: &Sim) -> Vec<(String, Option<RelicId>, sts2::core::exec::OptionText)> {
    let (req, _) = sim.pending_choice().expect("a pending choice");
    req.items
        .iter()
        .map(|i| match i {
            ChoiceItem::EventOption { key, relic, text, .. } => (key.clone(), *relic, text.clone()),
            other => panic!("unexpected item {other:?}"),
        })
        .collect()
}

fn s(v: &str) -> VarValue {
    VarValue::Str(v.to_string())
}

#[test]
fn future_of_potions_options_carry_their_own_vars() {
    let mut sim = at_map("TUIPOT", CharacterId::Ironclad);
    // A rare, a common and an uncommon potion (`PotionModel.Rarity`).
    for p in [PotionId::FairyInABottle, PotionId::FirePotion, PotionId::CureAll] {
        assert!(sts2::core::api::add_potion_silently(&mut sim.g, PlayerId::P0, p));
    }
    let plain = {
        // The same event entered by a twin: the option vars must not change anything else.
        let mut twin = sim.clone();
        twin.debug_enter_event(EventId::TheFutureOfPotions);
        twin
    };
    sim.debug_enter_event(EventId::TheFutureOfPotions);
    assert_eq!(sim.state_hash(), plain.state_hash());
    let opts = option_texts(&sim);
    assert_eq!(opts.len(), 3);
    let potions = [PotionId::FairyInABottle, PotionId::FirePotion, PotionId::CureAll];
    for (i, (key, relic, text)) in opts.iter().enumerate() {
        assert_eq!(key, "THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION");
        assert!(relic.is_none() && text.relic_state.is_none());
        let p = potions[i];
        let rarity = format!("{:?}", p.def().rarity).to_uppercase();
        // Title: the potion's rarity. Description: the potion, the card rarity it maps to, a rolled type.
        assert_eq!(text.title_vars, vec![("Rarity".to_string(), s(&format!("@gameplay_ui:POTION_RARITY.{rarity}")))]);
        assert_eq!(text.description_vars.len(), 3);
        assert_eq!(text.description_vars[0], ("Potion".to_string(), s(p.title())));
        assert_eq!(text.description_vars[1], ("Rarity".to_string(), s(&format!("@gameplay_ui:CARD_RARITY.{rarity}"))));
        let (k, VarValue::Str(ty)) = &text.description_vars[2] else { panic!("Type is text") };
        assert_eq!(k, "Type");
        assert!(["ATTACK", "SKILL", "POWER"].iter().any(|t| *ty == format!("@gameplay_ui:CARD_TYPE.{t}")), "{ty}");
    }
    // A common potion never rolls a Power.
    assert_ne!(opts[1].2.description_vars[2].1, s("@gameplay_ui:CARD_TYPE.POWER"));
    // The trade offers cards of the type the option announced.
    let announced = match &opts[0].2.description_vars[2].1 {
        VarValue::Str(t) => t.rsplit('.').next().unwrap().to_string(),
        _ => unreachable!(),
    };
    sim.step(Action::Select { idx: 0 });
    while sim.context() == Context::Choice(SelectKind::Rewards) {
        sim.step(Action::Select { idx: 0 });
    }
    let (req, _) = sim.pending_choice().expect("the card reward");
    assert!(!req.cards.is_empty());
    for c in &req.cards {
        assert_eq!(format!("{:?}", sim.g.card(*c).def().ty).to_uppercase(), announced);
    }
}

#[test]
fn doll_room_options_name_their_relic() {
    let mut sim = at_map("TUIDOLL", CharacterId::Silent);
    sim.debug_enter_event(EventId::DollRoom);
    // The first page's options have no vars of their own.
    assert!(option_texts(&sim).iter().all(|(_, _, t)| *t == Default::default()));
    sim.step(Action::Select { idx: 2 }); // Examine: all three dolls
    let opts = option_texts(&sim);
    assert_eq!(opts.len(), 3);
    for (key, relic, text) in &opts {
        assert_eq!(key, "DOLL_ROOM.pages.TAKE.options.TAKE");
        let relic = relic.expect("a doll");
        assert!(text.title_vars.is_empty());
        assert_eq!(text.description_vars, vec![("RelicName".to_string(), s(relic.title()))]);
    }
    let mut relics: Vec<RelicId> = opts.iter().map(|o| o.1.unwrap()).collect();
    relics.sort();
    relics.dedup();
    assert_eq!(relics.len(), 3);
}

#[test]
fn event_options_take_numeric_and_string_vars() {
    let o = event::EventOption::new("X.pages.INITIAL.options.A").with_var("Gold", 25).with_title_var("Name", "Anchor").with_description_var("Loss", Dec::from_i32(7));
    let t = o.text();
    assert_eq!(t.title_vars, vec![("Gold".to_string(), VarValue::Num(Dec::from_i32(25))), ("Name".to_string(), s("Anchor"))]);
    assert_eq!(t.description_vars, vec![("Gold".to_string(), VarValue::Num(Dec::from_i32(25))), ("Loss".to_string(), VarValue::Num(Dec::from_i32(7)))]);
    // An ancient's pre-configured relic travels with the option.
    let o = event::EventOption::new("OROBAS.pages.INITIAL.options.SEA_GLASS").with_relic(RelicId::SeaGlass).with_relic_state([3, 0, 0, 0, 0, 0]);
    assert_eq!(o.text().relic_state, Some([3, 0, 0, 0, 0, 0]));
}

#[test]
fn index_choices_carry_items() {
    sts2::init();
    let mut sim = Sim::sandbox(&SandboxSpec::new("TUIIDX", CharacterId::Ironclad));
    let relics = [RelicId::Anchor, RelicId::Vajra, RelicId::Lantern];
    let before = sim.g.clone();
    // Asked: the request lists the relics.
    let mut x = Exec::default();
    let r = card_select::choose_relic(&mut Cx::new(&mut sim.g, &mut x), PlayerId::P0, &relics, true, None);
    assert_eq!(r, Err(Interrupt::Suspend));
    let req = x.request.take().expect("a request");
    assert_eq!(req.kind, SelectKind::ChooseARelic);
    assert_eq!(req.option_count, 3);
    assert_eq!((req.min, req.max, req.can_skip), (1, 1, true));
    assert_eq!(req.items, relics.iter().map(|r| ChoiceItem::Relic(*r)).collect::<Vec<_>>());
    assert!(sim.g == before, "asking must not change the game");
    // Answered: the index comes back.
    let mut x = Exec { answers: vec![Answer { picks: vec![1], fingerprint: fingerprint(&req), belt: None }], ..Default::default() };
    assert_eq!(card_select::choose_relic(&mut Cx::new(&mut sim.g, &mut x), PlayerId::P0, &relics, true, None), Ok(Some(1)));
    // Labelled options.
    let labels = vec![ChoiceItem::Text("LEFT".to_string()), ChoiceItem::Text("RIGHT".to_string())];
    let mut x = Exec::default();
    assert_eq!(card_select::choose_index_of(&mut Cx::new(&mut sim.g, &mut x), PlayerId::P0, SelectKind::Options, labels.clone(), false, None), Err(Interrupt::Suspend));
    let req = x.request.take().unwrap();
    assert_eq!((req.option_count, req.items.clone()), (2, labels));
    // Nothing to choose from: no request. The item-less form still works.
    let mut x = Exec::default();
    assert_eq!(card_select::choose_index_of(&mut Cx::new(&mut sim.g, &mut x), PlayerId::P0, SelectKind::Options, Vec::new(), false, None), Ok(None));
    assert!(x.request.is_none());
    assert_eq!(card_select::choose_index(&mut Cx::new(&mut sim.g, &mut x), PlayerId::P0, SelectKind::Options, 4, false, None), Err(Interrupt::Suspend));
    let req = x.request.take().unwrap();
    assert_eq!(req.option_count, 4);
    assert!(req.items.is_empty());
}

#[test]
fn monster_move_log_names_the_monster_and_the_move() {
    sts2::init();
    let mut sim = Sim::sandbox(&SandboxSpec::new("TUIMOVE", CharacterId::Ironclad));
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::SingleAttackMoveMonster]));
    let enemy = sim.g.combat().enemies[0];
    let expected = view::monster_move_id(&sim.g, enemy).expect("a next move");
    sim.drain_events();
    sim.step(Action::EndTurn);
    let moves: Vec<_> = sim
        .drain_events()
        .into_iter()
        .filter_map(|e| match e {
            LogEvent::MonsterMove { creature, move_idx, monster, move_id } => Some((creature, move_idx, monster, move_id)),
            _ => None,
        })
        .collect();
    assert_eq!(moves.len(), 1);
    let (creature, _, monster, move_id) = &moves[0];
    assert_eq!((*creature, *monster), (enemy, MonsterId::SingleAttackMoveMonster));
    assert_eq!(move_id.as_ref(), expected);
    // The event survives a save (the log is part of it).
    sim.step(Action::EndTurn);
    let loaded = Sim::from_bytes(&sim.to_bytes()).unwrap();
    let mut loaded = loaded;
    assert_eq!(loaded.drain_events(), sim.drain_events());
}

#[test]
fn max_hp_changes_are_logged() {
    sts2::init();
    let mut sim = Sim::sandbox(&SandboxSpec::new("TUIMAXHP", CharacterId::Ironclad));
    sim.drain_events();
    sim.with_cx(|cx| creature::gain_max_hp(cx, CreatureId::PLAYER, Dec::from_i32(5)));
    sim.with_cx(|cx| creature::lose_max_hp(cx, CreatureId::PLAYER, Dec::from_i32(2), false));
    // No change, no event.
    sim.with_cx(|cx| creature::gain_max_hp(cx, CreatureId::PLAYER, Dec::ZERO));
    let deltas: Vec<i32> = sim
        .drain_events()
        .into_iter()
        .filter_map(|e| match e {
            LogEvent::MaxHpChanged { target, delta } if target == CreatureId::PLAYER => Some(delta),
            _ => None,
        })
        .collect();
    assert_eq!(deltas, [5, -2]);
}

fn sandbox_with(seed: &str, ch: CharacterId, deck: Option<Vec<(CardId, u8)>>, relics: &[RelicId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, ch);
    spec.deck = deck;
    spec.relics = Some(relics.to_vec());
    Sim::sandbox(&spec)
}

#[test]
fn relic_text_vars_come_from_the_relic_classes() {
    // Static string vars need no instance.
    let sim = sandbox_with("TUIREL", CharacterId::Ironclad, None, &[]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::PaelsClaw), [("EnchantmentName", TextVar::Enchantment(EnchantmentId::Goopy))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::PaelsGrowth), [("EnchantmentName", TextVar::Enchantment(EnchantmentId::Clone))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::RoyalStamp), [("Enchantment", TextVar::Enchantment(EnchantmentId::RoyallyApproved))]);
    assert!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::Anchor).is_empty());
    // Not held: per-instance values are empty or canonical.
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::SeaGlass), [("Character", TextVar::Empty)]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::DustyTome), [("AncientCard", TextVar::Empty)]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::TouchOfOrobas), [("StarterRelic", TextVar::Empty), ("UpgradedRelic", TextVar::Empty)]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::PaelsTooth), [("CardTitles", TextVar::Empty)]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::WongosMysteryTicket), [("RemainingCombats", TextVar::Int(5))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::BoneTea), [("Combats", TextVar::Int(1))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::EmberTea), [("Combats", TextVar::Int(5))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::WingedBoots), [("Rooms", TextVar::Int(3))]);
    // Archaic Tooth on offer: the Ironclad's Bash becomes Break.
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::ArchaicTooth), [("StarterCard", TextVar::Card(CardId::Bash)), ("AncientCard", TextVar::Card(CardId::Break))]);
    // On offer with configured slots (an ancient's `SetupForPlayer`).
    let silent = CharacterId::ALL.iter().position(|c| *c == CharacterId::Silent).unwrap() as i32 + 1;
    assert_eq!(view::offered_relic_text_vars(&sim.g, RelicId::SeaGlass, [silent, 0, 0, 0, 0, 0]), [("Character", TextVar::Character(CharacterId::Silent))]);
    let card = CardId::ALL.iter().position(|c| *c == CardId::Apotheosis).unwrap() as i32 + 1;
    assert_eq!(view::offered_relic_text_vars(&sim.g, RelicId::DustyTome, [card, 0, 0, 0, 0, 0]), [("AncientCard", TextVar::Card(CardId::Apotheosis))]);

    // Held: the instance's slots.
    let held = [RelicId::SeaGlass, RelicId::TouchOfOrobas, RelicId::PaelsTooth, RelicId::WongosMysteryTicket, RelicId::BoneTea, RelicId::EmberTea, RelicId::WingedBoots, RelicId::ArchaicTooth];
    let mut sim = sandbox_with("TUIREL2", CharacterId::Silent, Some(vec![(CardId::Suppress, 0), (CardId::Backflip, 1)]), &held);
    let idx = |all: usize| all as i32 + 1;
    let slot = |sim: &mut Sim, id: RelicId, i: usize, v: i32| {
        let r = sim.g.get_relic_of(PlayerId::P0, id).unwrap();
        sim.g.relic_mut(r).unwrap().state[i] = v;
    };
    slot(&mut sim, RelicId::SeaGlass, 0, idx(CharacterId::ALL.iter().position(|c| *c == CharacterId::Defect).unwrap()));
    slot(&mut sim, RelicId::TouchOfOrobas, 0, idx(RelicId::ALL.iter().position(|c| *c == RelicId::RingOfTheSnake).unwrap()));
    slot(&mut sim, RelicId::TouchOfOrobas, 1, idx(RelicId::ALL.iter().position(|c| *c == RelicId::RingOfTheDrake).unwrap()));
    let backflip = sim.g.players[0].deck[1];
    slot(&mut sim, RelicId::PaelsTooth, 0, backflip.0 as i32 + 1);
    slot(&mut sim, RelicId::WongosMysteryTicket, 0, 2);
    slot(&mut sim, RelicId::BoneTea, 0, 1);
    slot(&mut sim, RelicId::EmberTea, 0, 3);
    slot(&mut sim, RelicId::WingedBoots, 0, 1);
    let hash = sim.state_hash();
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::SeaGlass), [("Character", TextVar::Character(CharacterId::Defect))]);
    assert_eq!(
        view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::TouchOfOrobas),
        [("StarterRelic", TextVar::Relic(RelicId::RingOfTheSnake)), ("UpgradedRelic", TextVar::Relic(RelicId::RingOfTheDrake))]
    );
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::PaelsTooth), [("CardTitles", TextVar::Cards(vec![backflip]))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::WongosMysteryTicket), [("RemainingCombats", TextVar::Int(3))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::BoneTea), [("Combats", TextVar::Int(0))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::EmberTea), [("Combats", TextVar::Int(2))]);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::WingedBoots), [("Rooms", TextVar::Int(2))]);
    // The held Archaic Tooth names the ancient card in the deck and the starter it came from.
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::ArchaicTooth), [("StarterCard", TextVar::Card(CardId::Neutralize)), ("AncientCard", TextVar::Card(CardId::Suppress))]);
    let r = sim.g.get_relic_of(PlayerId::P0, RelicId::WongosMysteryTicket).unwrap();
    assert_eq!(view::relic_inst_text_vars(&sim.g, r), [("RemainingCombats", TextVar::Int(3))]);
    // More combats than the ticket needs: never negative.
    slot(&mut sim, RelicId::WongosMysteryTicket, 0, 9);
    assert_eq!(view::relic_text_vars(&sim.g, PlayerId::P0, RelicId::WongosMysteryTicket), [("RemainingCombats", TextVar::Int(0))]);
    slot(&mut sim, RelicId::WongosMysteryTicket, 0, 2);
    assert_eq!(sim.state_hash(), hash, "queries must not change the game");
}

#[test]
fn mad_science_text_vars_come_from_the_card() {
    let mut sim = sandbox_with("TUIMAD", CharacterId::Ironclad, Some(vec![(CardId::MadScience, 0), (CardId::StrikeIronclad, 0)]), &[]);
    let (mad, strike) = (sim.g.players[0].deck[0], sim.g.players[0].deck[1]);
    assert!(view::card_text_vars(&sim.g, strike).is_empty());
    let flags = |sim: &Sim| -> Vec<&'static str> {
        view::card_text_vars(&sim.g, mad).into_iter().filter(|(_, v)| *v == TextVar::Flag(true)).map(|(k, _)| k).collect()
    };
    assert_eq!(view::card_text_vars(&sim.g, mad).len(), 10);
    assert!(flags(&sim).is_empty());
    // `TinkerTimeRider` = Choking (3), in slot 1.
    sim.g.card_mut(mad).state[1] = 3;
    assert_eq!(flags(&sim), ["HasRider", "Choking"]);
    sim.g.card_mut(mad).state[1] = 9;
    assert_eq!(flags(&sim), ["HasRider", "Improvement"]);
}

#[test]
fn finished_event_keeps_its_closing_page() {
    let mut sim = at_map("TUICLOSE", CharacterId::Ironclad);
    // Neow has just finished.
    assert_eq!(event::closing_page(&sim.g), Some((EventId::Neow, "NEOW.pages.DONE.description")));
    sim.debug_enter_event(EventId::DollRoom);
    // While the event is open there is no closing page.
    assert!(event::closing_page(&sim.g).is_none());
    sim.step(Action::Select { idx: 0 }); // a random doll: the event finishes
    // Finishing is not a decision: the game is back on the map with its usual actions.
    assert_eq!(sim.context(), Context::Map);
    assert!(sim.pending_choice().is_none());
    let legal = sim.legal_actions().to_vec();
    assert!(legal.iter().any(|a| matches!(a, Action::Travel { .. })));
    assert!(legal.iter().all(|a| matches!(a, Action::Travel { .. } | Action::UsePotion { .. } | Action::DiscardPotion { .. })));
    let (id, page) = event::closing_page(&sim.g).expect("a closing page");
    assert_eq!(id, EventId::DollRoom);
    assert!(["DOLL_ROOM.pages.DAUGHTER_OF_WIND.description", "DOLL_ROOM.pages.MR_STRUGGLES.description", "DOLL_ROOM.pages.FABLE.description"].contains(&page), "{page}");
    // The event's vars are still there for the text.
    assert_eq!(event::var_int(&sim.g, "ExamineHpLoss"), 15);
    // Saved with the game.
    let loaded = Sim::from_bytes(&sim.to_bytes()).unwrap();
    assert_eq!(event::closing_page(&loaded.g).map(|(i, p)| (i, p.to_string())), Some((id, page.to_string())));
    assert_eq!(loaded.state_hash(), sim.state_hash());
    // Entering the next room drops it.
    let travel = legal.iter().copied().find(|a| matches!(a, Action::Travel { .. })).unwrap();
    sim.step(travel);
    assert!(event::closing_page(&sim.g).is_none());
}

#[test]
fn rest_site_option_numbers() {
    let mut sim = sandbox_with("TUIREST", CharacterId::Ironclad, None, &[RelicId::Girya, RelicId::PumpkinCandle]);
    assert_eq!((rest::COOK_CARDS_TO_REMOVE, rest::COOK_MAX_HP_GAIN, rest::KINDLE_AMOUNT, rest::MAX_LIFTS), (2, 9, 5, 3));
    assert_eq!(rest::option_text_vars(&sim.g, PlayerId::P0, RestOption::Cook), [("Cards", 2), ("MaxHp", 9)]);
    assert_eq!(rest::option_text_vars(&sim.g, PlayerId::P0, RestOption::Kindle), [("RekindleAmount", 5)]);
    assert_eq!(rest::option_text_vars(&sim.g, PlayerId::P0, RestOption::Smith { count: 2 }), [("Count", 2)]);
    // 30% of the Ironclad's 80 Max HP.
    assert_eq!(rest::option_text_vars(&sim.g, PlayerId::P0, RestOption::Heal), [("Heal", 24)]);
    assert_eq!(rest::option_text_vars(&sim.g, PlayerId::P0, RestOption::Lift), [("LiftsLeft", 3)]);
    let girya = sim.g.get_relic_of(PlayerId::P0, RelicId::Girya).unwrap();
    sim.g.relic_mut(girya).unwrap().state[0] = 2; // `TimesLifted`
    assert_eq!(rest::option_text_vars(&sim.g, PlayerId::P0, RestOption::Lift), [("LiftsLeft", 1)]);
    for o in [RestOption::Dig, RestOption::Clone, RestOption::Hatch] {
        assert!(rest::option_text_vars(&sim.g, PlayerId::P0, o).is_empty());
    }
}

#[test]
fn legal_actions_are_available_from_a_shared_reference() {
    sts2::init();
    let mut sim = Sim::new_run("TUILEGAL", CharacterId::Defect, 0);
    let mut rng = sts2::core::dotnet::Rng::new(11);
    for _ in 0..600 {
        if matches!(sim.context(), Context::RunOver { .. }) {
            break;
        }
        let listed = (&sim).list_legal_actions();
        let legal = sim.legal_actions().to_vec();
        assert_eq!(listed, legal);
        let a = legal[rng.next_int(legal.len() as i32) as usize];
        sim.step(a);
    }
    assert_eq!(sim.list_legal_actions(), sim.legal_actions().to_vec());
}

#[test]
fn debug_gold_and_potions_survive_a_pending_choice() {
    sts2::init();
    // Neow's options are pending.
    let mut sim = Sim::new_run("TUIDEBUG", CharacterId::Ironclad, 0);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Event));
    let request = sim.pending_choice().unwrap().0.clone();
    let mut plain = sim.clone();
    let gold = sim.g.players[0].gold;
    sim.debug_add_gold(50);
    assert!(sim.debug_give_potion(PotionId::FirePotion));
    // Same screen, new belongings, and the potion is usable from it.
    assert_eq!(sim.pending_choice().unwrap().0, &request);
    assert_eq!(sim.g.players[0].gold, gold + 50);
    assert_eq!(sim.g.players[0].potions[0].as_ref().map(|p| p.id), Some(PotionId::FirePotion));
    assert!(sim.legal_actions().contains(&Action::DiscardPotion { slot: 0 }));
    assert_eq!(sim.list_legal_actions(), sim.legal_actions().to_vec());
    // Answering replays the root: the edits are still there, nothing else differs in the choice made.
    sim.verify_replay = true;
    sim.step(Action::Select { idx: 0 });
    plain.step(Action::Select { idx: 0 });
    assert_eq!(sim.context(), plain.context());
    assert_eq!(sim.g.players[0].gold - plain.g.players[0].gold, 50);
    assert!(sim.g.players[0].potions.iter().flatten().any(|p| p.id == PotionId::FirePotion));
    // Survives a save while pending.
    let mut sim2 = Sim::new_run("TUIDEBUG", CharacterId::Ironclad, 0);
    sim2.debug_add_gold(-10_000);
    assert_eq!(sim2.g.players[0].gold, 0);
    let mut loaded = Sim::from_bytes(&sim2.to_bytes()).unwrap();
    loaded.step(Action::Select { idx: 0 });
    sim2.step(Action::Select { idx: 0 });
    assert_eq!(loaded.state_hash(), sim2.state_hash());
    // A full belt takes nothing more.
    let mut full = Sim::new_run("TUIDEBUG", CharacterId::Ironclad, 0);
    let slots = full.g.players[0].potions.len();
    for _ in 0..slots {
        assert!(full.debug_give_potion(PotionId::BlockPotion));
    }
    let hash = full.state_hash();
    assert!(!full.debug_give_potion(PotionId::BlockPotion));
    assert_eq!(full.state_hash(), hash);
    // With nothing pending the edit is applied directly.
    let mut map = at_map("TUIDEBUG2", CharacterId::Silent);
    let gold = map.g.players[0].gold;
    map.debug_add_gold(7);
    assert_eq!(map.g.players[0].gold, gold + 7);
    assert!(map.debug_give_potion(PotionId::FirePotion) || map.g.players[0].potions.iter().all(|p| p.is_some()));
}
