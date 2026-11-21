//! Run layer: port of `RunManager`, `RunState`, `ActModel` room generation and the room flows.
//!
//! Control flow is straight-line code that raises player decisions through [`Cx::choose`]
//! (rewards, shop, rest site, events), so a whole room visit is one replayable root. Combat is
//! the exception: its many decisions are separate roots, and the room flow resumes from
//! [`pump`] when the combat ends.

pub mod event;
pub mod odds;
pub mod relic_bag;
pub mod rest;
pub mod rewards;
pub mod shop;
pub mod treasure;
pub mod types;

use crate::combat::{self, CombatSetup};
use crate::dispatch as hook;
use crate::dotnet::grabbag::GrabBag;
use crate::dotnet::hash::deterministic_hash_code;
use crate::dotnet::Rng;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::hooks::RoomInfo;
use crate::map::{self, MapCoord, MapParams, MapPointType, PointId};
use crate::registry::{card_b, encounter_b, event_b, relic_b};
use crate::state::*;
use crate::types::*;

use types::*;

// ------------------------------------------------------------------ small shared helpers

/// `RunState.CreateCard(canonical, owner)`: a new pile-less card owned by the player.
pub fn create_card(g: &mut Game, owner: PlayerId, id: CardId) -> CardUid {
    let mut inst = CardInst::new(id);
    inst.owner = owner;
    let uid = g.alloc_card(inst);
    card_b(id).after_created(g, uid);
    uid
}

/// `RunState.CloneCard(card)`: a pile-less copy of a deck card.
pub fn clone_card(g: &mut Game, card: CardUid) -> CardUid {
    let mut inst = g.card(card).clone();
    inst.pile = PileType::None;
    inst.current_target = None;
    inst.current_play_index = 0;
    inst.deck_version = None;
    inst.removed = false;
    inst.live = true;
    g.alloc_card(inst)
}

/// `Hook.ModifyCardBeingAddedToDeck`: returns the card that should actually enter the deck.
pub fn modify_card_being_added_to_deck(cx: &mut Cx, card: CardUid) -> R<CardUid> {
    hook::modify_card_being_added_to_deck(cx, card)
}

/// Adds a card to the player's deck without hooks (run setup).
pub fn add_starting_card(g: &mut Game, p: PlayerId, id: CardId) -> CardUid {
    let uid = create_card(g, p, id);
    g.card_mut(uid).floor_added = 1;
    g.card_mut(uid).pile = PileType::Deck;
    g.player_mut(p).deck.push(uid);
    uid
}

/// `RelicGrabBag.Remove` on player `p`'s and the shared grab bag.
pub fn remove_relic_from_grab_bags(g: &mut Game, p: PlayerId, id: RelicId) {
    if g.run.is_some() {
        g.player_mut(p).relic_bag.remove(id);
        g.run_mut().shared_bag.remove(id);
    }
}

/// Runs `f` with one of the game's RNGs detached, so `f` can also read the game.
pub fn with_rng<T>(g: &mut Game, sel: RngSel, f: impl FnOnce(&mut Game, &mut Rng) -> T) -> T {
    let placeholder = Rng::new(0);
    let mut rng = match sel {
        RngSel::Run(s) => std::mem::replace(&mut g.rngs[s as usize], placeholder),
        RngSel::Player(p, s) => std::mem::replace(&mut g.player_mut(p).rngs[s as usize], placeholder),
        RngSel::Event => std::mem::replace(&mut g.run_mut().event.as_mut().expect("event").rng, placeholder),
    };
    let out = f(g, &mut rng);
    match sel {
        RngSel::Run(s) => g.rngs[s as usize] = rng,
        RngSel::Player(p, s) => g.player_mut(p).rngs[s as usize] = rng,
        RngSel::Event => g.run_mut().event.as_mut().expect("event").rng = rng,
    }
    out
}

/// Content-defined card filters for [`CardFilter::Custom`].
pub fn card_filter_fn(i: u16) -> fn(CardId) -> bool {
    crate::registry::reg().card_filters.get(i as usize).copied().unwrap_or(|_| true)
}

/// A custom card-reward alternative was chosen: let its owner act.
pub fn card_reward_alt_selected(cx: &mut Cx, owner: RelicId, reward: &mut CardReward) -> R {
    relic_b(owner).on_card_reward_alternative(cx, reward)
}

pub fn room_info_for(room_type: RoomType) -> RoomInfo {
    RoomInfo { room_type, encounter: None, is_combat: false }
}

// ------------------------------------------------------------------ run creation

/// `ActModel.GetRandomList(new Rng(seed, "act_selection"), unlockState, false)`
fn select_acts(seed: u32) -> Vec<ActId> {
    let mut rng = Rng::named(seed, "act_selection");
    let mut by_index: Vec<Vec<ActId>> = Vec::new();
    for &a in ACT_ORDER {
        let idx = a.def().index as usize;
        while by_index.len() <= idx {
            by_index.push(Vec::new());
        }
        by_index[idx].push(a);
    }
    by_index.iter().map(|list| rng.next_item(list).expect("No unlocked acts for index")).collect()
}

fn new_act_state(id: ActId) -> ActState {
    ActState {
        id,
        events: Vec::new(),
        events_visited: 0,
        normal_encounters: Vec::new(),
        normal_visited: 0,
        elite_encounters: Vec::new(),
        elite_visited: 0,
        boss_visited: 0,
        boss: None,
        second_boss: None,
        ancient: None,
        shared_ancient_subset: Vec::new(),
    }
}

/// Builds a game ready for [`start_run`]: character, starting deck and relics, chosen acts.
pub fn new_run_game(seed: &str, character: CharacterId, ascension: u8) -> Game {
    new_coop_run_game(seed, &[character], ascension)
}

/// [`new_run_game`] with one player per character, in slot order.
pub fn new_coop_run_game(seed: &str, characters: &[CharacterId], ascension: u8) -> Game {
    let mut g = crate::api::new_coop_game(seed, characters, ascension);
    for p in g.player_ids() {
        let ch = g.player(p).character.def();
        for &id in ch.deck {
            add_starting_card(&mut g, p, id);
        }
        for &id in ch.relics {
            let r = crate::api::add_relic_silently(&mut g, p, id);
            if let Some(inst) = g.relic_mut(r) {
                inst.floor_added = 1;
            }
        }
    }
    let acts = select_acts(g.seed).into_iter().map(new_act_state).collect();
    g.run = Some(Box::new(Run {
        acts,
        map: None,
        visited: Vec::new(),
        act_floor: 0,
        history: Vec::new(),
        visited_events: Vec::new(),
        unknown_odds: [0; 4],
        shared_bag: RelicGrabBag { refresh_allowed: true, ..Default::default() },
        started_with_neow: true,
        prerolled_monster_hp: Vec::new(),
        wax_reward_relics: Vec::new(),
        pending_encounter_state: None,
        last_encounter_state: [0; 4],
        phase: Phase::NotStarted,
        room_type: RoomType::Unassigned,
        after_combat: None,
        extra_rewards: Vec::new(),
        event: None,
        event_room_entered: false,
        map_votes: Vec::new(),
        offered_rewards: Vec::new(),
        shops: Vec::new(),
        flags: [0; 8],
    }));
    odds::reset_unknown_odds(g.run_mut());
    g
}

/// `RunManager.InitializeNewRun` + `GenerateRooms` + `FinalizeStartingRelics` + `EnterAct(0)`.
pub fn start_run(cx: &mut Cx) -> R {
    // InitializeNewRun
    with_rng(cx.g, RngSel::Run(Stream::UpFront), |g, rng| {
        let shared = relic_bag::unlocked_relics(RelicPoolId::SharedRelicPool);
        g.run_mut().shared_bag.populate(shared, rng);
        // MP-APPROX: each player's bag is populated in slot order from the same stream.
        for p in g.player_ids() {
            let ch = g.player(p).character;
            g.player_mut(p).relic_bag.populate_for_player(ch, rng);
        }
    });
    // AscensionManager.ApplyEffectsTo
    for p in cx.player_ids() {
        if cx.has_ascension(Ascension::TightBelt) {
            crate::cmd::player::lose_max_potion_count(cx.g, p, 1);
        }
        if cx.has_ascension(Ascension::AscendersBane) {
            add_starting_card(cx.g, p, CardId::AscendersBane);
        }
    }
    generate_rooms(cx.g);
    // FinalizeStartingRelics
    let relics: Vec<(RelicRef, RelicId)> = cx.players.iter().flat_map(|pl| pl.relics.iter()).map(|r| (r.uid, r.id)).collect();
    for (r, id) in relics {
        relic_b(id).after_obtained(cx, r)?;
    }
    enter_act(cx, 0)
}

fn shares_tags_with(a: EncounterId, b: Option<EncounterId>) -> bool {
    match b {
        Some(b) => a.def().tags.iter().any(|t| b.def().tags.contains(t)),
        None => false,
    }
}

/// `ActModel.AddWithoutRepeatingTags`
fn add_without_repeating_tags(list: &mut Vec<EncounterId>, bag: &mut GrabBag<EncounterId>, rng: &mut Rng) {
    let last = list.last().copied();
    let pred = |e: &EncounterId| !shares_tags_with(*e, last) && Some(*e) != last;
    let picked = bag.grab_and_remove(rng, Some(&pred)).or_else(|| bag.grab_and_remove(rng, None));
    if let Some(e) = picked {
        list.push(e);
    }
}

fn encounters_where(act: ActId, f: impl Fn(&EncounterDef) -> bool) -> Vec<EncounterId> {
    act.def().encounters.iter().copied().filter(|e| f(e.def())).collect()
}

/// `ActModel.GenerateRooms(rng, unlockState)`
fn generate_act_rooms(act: &mut ActState, rng: &mut Rng) {
    let def = act.id.def();
    let mut events: Vec<EventId> = def.events.iter().chain(SHARED_EVENTS.iter()).copied().collect();
    rng.shuffle(&mut events);
    act.events = events;
    let weak = encounters_where(act.id, |e| e.room == RoomType::Monster && e.is_weak);
    let regular = encounters_where(act.id, |e| e.room == RoomType::Monster && !e.is_weak);
    let elites = encounters_where(act.id, |e| e.room == RoomType::Elite);
    let bosses = encounters_where(act.id, |e| e.room == RoomType::Boss);
    let mut bag = GrabBag::new();
    for _ in 0..def.weak_encounters {
        if !bag.any() {
            for &e in &weak {
                bag.add(e, 1.0);
            }
        }
        add_without_repeating_tags(&mut act.normal_encounters, &mut bag, rng);
    }
    let mut bag = GrabBag::new();
    for _ in def.weak_encounters..def.base_rooms {
        if !bag.any() {
            for &e in &regular {
                bag.add(e, 1.0);
            }
        }
        add_without_repeating_tags(&mut act.normal_encounters, &mut bag, rng);
    }
    let mut bag = GrabBag::new();
    for _ in 0..15 {
        if !bag.any() {
            for &e in &elites {
                bag.add(e, 1.0);
            }
        }
        add_without_repeating_tags(&mut act.elite_encounters, &mut bag, rng);
    }
    act.boss = rng.next_item(&bosses);
    let ancients: Vec<EventId> = def.ancients.iter().chain(act.shared_ancient_subset.iter()).copied().collect();
    act.ancient = rng.next_item(&ancients);
}

/// `RunManager.GenerateRooms()`
fn generate_rooms(g: &mut Game) {
    let double_boss = g.has_ascension(Ascension::DoubleBoss);
    with_rng(g, RngSel::Run(Stream::UpFront), |g, rng| {
        let mut list: Vec<EventId> = SHARED_ANCIENTS.to_vec();
        rng.shuffle(&mut list);
        let run = g.run_mut();
        for act in run.acts.iter_mut().skip(1) {
            let count = rng.next_int(list.len() as i32 + 1) as usize;
            let taken: Vec<EventId> = list.iter().copied().take(count).collect();
            list.retain(|e| !taken.contains(e));
            act.shared_ancient_subset = taken;
        }
        let n = run.acts.len();
        for (i, act) in run.acts.iter_mut().enumerate() {
            generate_act_rooms(act, rng);
            if i == n - 1 && double_boss {
                let others: Vec<EncounterId> = encounters_where(act.id, |e| e.room == RoomType::Boss).into_iter().filter(|e| Some(*e) != act.boss).collect();
                act.second_boss = rng.next_item(&others);
            }
        }
    });
}

// ------------------------------------------------------------------ acts and map

fn cur_act(g: &Game) -> &ActState {
    &g.run().acts[g.act_index as usize]
}
fn cur_act_mut(g: &mut Game) -> &mut ActState {
    let i = g.act_index as usize;
    &mut g.run_mut().acts[i]
}

/// `RunManager.GenerateMap()`
pub fn generate_map(cx: &mut Cx) -> R {
    let act = cur_act(cx.g);
    let params = MapParams {
        act: act.id,
        ascension: cx.ascension,
        replace_treasure_with_elites: false,
        has_second_boss: act.second_boss.is_some(),
        counts_override: None,
        enable_pruning: true,
    };
    let mut rng = Rng::named(cx.seed, &format!("act_{}_map", cx.act_index + 1));
    let m = map::generate_standard(&mut rng, &params);
    cx.run_mut().map = Some(m);
    let idx = cx.act_index;
    hook::modify_generated_map(cx, idx)?;
    if !cx.run().started_with_neow && cx.act_index == 0 {
        let m = cx.run_mut().map.as_mut().expect("map");
        let s = m.start;
        m.points[s as usize].ty = MapPointType::Monster;
    }
    Ok(())
}

/// `RunManager.EnterAct(index)`
pub fn enter_act(cx: &mut Cx, index: i32) -> R {
    exit_current_rooms(cx);
    // SetActInternal
    cx.act_index = index;
    cx.run_mut().visited.clear();
    odds::reset_unknown_odds(cx.run_mut());
    generate_map(cx)?;
    if index == 0 && cx.run().started_with_neow {
        // The first room is entered as its own root (see `enter_act_start_room`), so that its
        // choices do not replay run setup and map generation.
        cx.run_mut().phase = Phase::ActStart;
        Ok(())
    } else {
        cx.run_mut().phase = Phase::Map;
        hook::after_act_entered(cx)
    }
}

/// The tail of `RunManager.EnterAct(0)`: enter the starting (Neow) room, then `AfterActEntered`.
///
/// `EnterMapCoord` returns once the event room has been entered (its first page is up), so the
/// hook runs before the player picks an option; here the whole room runs inside
/// `enter_map_coord`, and the event flow fires the hook at that point (`flush_act_entered`).
pub fn enter_act_start_room(cx: &mut Cx) -> R {
    let start = {
        let m = cx.run().map.as_ref().expect("map");
        m.p(m.start).coord
    };
    cx.x.act_entered_pending = true;
    enter_map_coord(cx, start)?;
    flush_act_entered(cx)
}

/// `Hook.AfterActEntered` for act 1, once: called when the starting room has been entered.
pub(crate) fn flush_act_entered(cx: &mut Cx) -> R {
    if std::mem::take(&mut cx.x.act_entered_pending) {
        hook::after_act_entered(cx)?;
    }
    Ok(())
}

/// Records player `who`'s vote for the next map point. Returns the point to travel to once every
/// living player has voted.
// MP-APPROX: the map-vote synchronizer is not preserved: the point with most votes wins, a tie goes
// to the point voted by the lowest slot among the tied ones.
pub fn vote_travel(g: &mut Game, who: PlayerId, coord: MapCoord) -> Option<MapCoord> {
    let n = g.players.len();
    let living: Vec<bool> = g.player_ids().map(|p| g.is_alive(p.creature())).collect();
    let votes = &mut g.run_mut().map_votes;
    votes.resize(n, None);
    votes[who.idx()] = Some(coord);
    if (0..n).any(|k| living[k] && votes[k].is_none()) {
        return None;
    }
    let cast: Vec<MapCoord> = votes.iter().flatten().copied().collect();
    let best = cast.iter().map(|c| cast.iter().filter(|d| *d == c).count()).max().unwrap_or(0);
    let winner = cast.iter().copied().find(|c| cast.iter().filter(|d| *d == c).count() == best);
    votes.clear();
    winner
}

/// Whether player `who` has voted for the next map point.
pub fn has_voted(g: &Game, who: PlayerId) -> bool {
    g.run().map_votes.get(who.idx()).is_some_and(|v| v.is_some())
}

/// `RunState.CurrentMapPoint`
pub fn current_map_point(g: &Game) -> Option<PointId> {
    let run = g.run();
    let c = run.visited.last()?;
    run.map.as_ref()?.get_point(c.col, c.row)
}

/// Points the player may travel to next (`MapTravel.GetTravelablePointsFrom`).
pub fn travelable_coords(g: &Game) -> Vec<MapCoord> {
    let run = g.run();
    let Some(m) = run.map.as_ref() else { return Vec::new() };
    match current_map_point(g) {
        None => vec![m.p(m.start).coord],
        Some(p) => {
            if hook::should_allow_free_travel(g) {
                let row = m.points_in_row(m.p(p).coord.row + 1);
                if !row.is_empty() {
                    return row.into_iter().map(|q| m.p(q).coord).collect();
                }
            }
            m.p(p).children.iter().map(|q| m.p(*q).coord).collect()
        }
    }
}

fn total_floor(run: &Run) -> i32 {
    run.history.iter().map(|l| l.len() as i32).sum()
}

/// `RunManager.EnterMapCoord(coord)`
pub fn enter_map_coord(cx: &mut Cx, coord: MapCoord) -> R {
    if cx.run().visited.contains(&coord) {
        return Ok(());
    }
    cx.run_mut().visited.push(coord);
    let point_type = {
        let m = cx.run().map.as_ref().expect("map");
        let p = m.get_point(coord.col, coord.row).expect("map point");
        m.p(p).ty
    };
    enter_map_point(cx, coord.row + 1, point_type)
}

/// `RunManager.BuildRoomTypeBlacklist`
fn room_type_blacklist(g: &Game) -> Vec<RoomType> {
    let run = g.run();
    let prev_had_shop = run.history.last().and_then(|l| l.last()).is_some_and(|e| e.rooms.contains(&RoomType::Shop));
    let all_children_shops = match (current_map_point(g), run.map.as_ref()) {
        (Some(p), Some(m)) => {
            let ch = &m.p(p).children;
            !ch.is_empty() && ch.iter().all(|c| m.p(*c).ty == MapPointType::Shop)
        }
        _ => false,
    };
    if prev_had_shop || all_children_shops {
        vec![RoomType::Shop]
    } else {
        Vec::new()
    }
}

/// `RoomSet.EnsureNextEventIsValid` + `ActModel.PullNextEvent`
fn pull_next_event(g: &mut Game) -> EventId {
    let n = cur_act(g).events.len();
    for _ in 0..n {
        let next = {
            let a = cur_act(g);
            a.events[(a.events_visited as usize) % n]
        };
        if event_b(next).is_allowed(g) && !g.run().visited_events.contains(&next) {
            break;
        }
        cur_act_mut(g).events_visited += 1;
    }
    let next = {
        let a = cur_act(g);
        a.events[(a.events_visited as usize) % n]
    };
    let ev = hook::modify_next_event(g, next);
    g.run_mut().visited_events.push(ev);
    ev
}

/// `ActModel.PullNextEncounter(roomType)`
fn pull_next_encounter(g: &Game, room_type: RoomType) -> EncounterId {
    let a = cur_act(g);
    match room_type {
        RoomType::Monster => a.normal_encounters[(a.normal_visited as usize) % a.normal_encounters.len()],
        RoomType::Elite => a.elite_encounters[(a.elite_visited as usize) % a.elite_encounters.len()],
        RoomType::Boss => {
            if a.boss_visited != 0 && a.second_boss.is_some() {
                a.second_boss.expect("second boss")
            } else {
                a.boss.expect("RoomSet.Boss not set")
            }
        }
        _ => panic!("roomType"),
    }
}

/// `RoomSet.MarkVisited(roomType)`
fn mark_room_visited(g: &mut Game, room_type: RoomType) {
    let a = cur_act_mut(g);
    match room_type {
        RoomType::Monster => a.normal_visited += 1,
        RoomType::Elite => a.elite_visited += 1,
        RoomType::Event => a.events_visited += 1,
        RoomType::Boss => a.boss_visited += 1,
        _ => {}
    }
}

fn exit_current_rooms(cx: &mut Cx) {
    combat::dispose_in(cx);
    let g = &mut *cx.g;
    if let Some(run) = g.run.as_deref_mut() {
        run.event = None;
        run.event_room_entered = false;
        run.prerolled_monster_hp.clear();
        run.shops.clear();
        run.after_combat = None;
        run.extra_rewards.clear();
        run.offered_rewards.clear();
    }
}

/// The room a map point resolves to.
enum Room {
    Combat(EncounterId),
    Treasure,
    Shop,
    Event(EventId),
    RestSite,
}

/// `RunManager.EnterMapPointInternal(actFloor, pointType, null, saveGame)`
fn enter_map_point(cx: &mut Cx, act_floor: i32, point_type: MapPointType) -> R {
    cx.run_mut().act_floor = act_floor;
    exit_current_rooms(cx);
    let blacklist = room_type_blacklist(cx.g);
    // RollRoomTypeFor
    let room_type = match point_type {
        MapPointType::Unassigned => RoomType::Unassigned,
        MapPointType::Unknown => odds::roll_unknown_room_type(cx.g, &blacklist),
        MapPointType::Shop => RoomType::Shop,
        MapPointType::Treasure => RoomType::Treasure,
        MapPointType::RestSite => RoomType::RestSite,
        MapPointType::Monster => RoomType::Monster,
        MapPointType::Elite => RoomType::Elite,
        MapPointType::Boss => RoomType::Boss,
        MapPointType::Ancient => RoomType::Event,
    };
    // CreateRoom
    let room = match room_type {
        RoomType::Monster | RoomType::Elite | RoomType::Boss => Room::Combat(pull_next_encounter(cx.g, room_type)),
        RoomType::Treasure => Room::Treasure,
        RoomType::Shop => Room::Shop,
        RoomType::Event => Room::Event(if point_type == MapPointType::Ancient { cur_act(cx.g).ancient.expect("RoomSet.Ancient not set") } else { pull_next_event(cx.g) }),
        RoomType::RestSite => Room::RestSite,
        _ => panic!("Unexpected RoomType: {room_type:?}"),
    };
    // AppendToMapPointHistory
    {
        let idx = cx.act_index as usize;
        let run = cx.run_mut();
        while run.history.len() <= idx {
            run.history.push(Vec::new());
        }
        run.history[idx].push(MapHistoryEntry { point_type, rooms: vec![room_type] });
        let tf = total_floor(run);
        cx.total_floor = tf;
    }
    // EnterRoom -> EnterRoomInternal
    cx.run_mut().room_type = room_type;
    cx.run_mut().phase = Phase::Room;
    let info = RoomInfo {
        room_type,
        encounter: match &room {
            Room::Combat(e) => Some(*e),
            _ => None,
        },
        is_combat: matches!(room, Room::Combat(_)),
    };
    hook::before_room_entered(cx, &info)?;
    match room {
        Room::Combat(e) => {
            mark_room_visited(cx.g, room_type);
            cx.run_mut().after_combat = Some(AfterCombat::RoomRewards);
            start_room_combat(cx, e)?;
        }
        Room::Treasure => {
            mark_room_visited(cx.g, room_type);
            treasure::visit(cx)?;
            proceed_from_room(cx)?;
        }
        Room::Shop => {
            mark_room_visited(cx.g, room_type);
            shop::visit(cx)?;
            proceed_from_room(cx)?;
        }
        Room::RestSite => {
            mark_room_visited(cx.g, room_type);
            rest::visit(cx)?;
            proceed_from_room(cx)?;
        }
        Room::Event(ev) => {
            mark_room_visited(cx.g, room_type);
            visit_event_room(cx, ev)?;
            if cx.run().phase == Phase::Room {
                proceed_from_room(cx)?;
            }
        }
    }
    Ok(())
}

/// An event room for the party: a shared event runs once, for the first living player (player 0 in
/// single player); any other event runs for each living player in slot order, each with their own
/// instance.
// MP-APPROX: the players go through their instances one after another; one whose event starts a
// fight ends the room for the others.
pub fn visit_event_room(cx: &mut Cx, ev: EventId) -> R {
    if !cx.is_multiplayer() {
        return event::visit(cx, PlayerId::P0, ev);
    }
    if event_b(ev).is_shared() {
        // MP-APPROX: the party's event is driven by its first living player.
        let owner = cx.player_ids().find(|p| cx.is_alive(p.creature())).unwrap_or(PlayerId::P0);
        return event::visit(cx, owner, ev);
    }
    for p in cx.player_ids() {
        if cx.run().phase != Phase::Room || cx.lost {
            break;
        }
        // A player who died outside combat takes no part (as for shops and rest sites).
        if cx.is_alive(p.creature()) {
            event::visit(cx, p, ev)?;
        }
    }
    Ok(())
}

/// Starts a combat for the current room and switches to the combat phase (or straight to its
/// aftermath if it ended immediately).
pub fn start_room_combat(cx: &mut Cx, encounter: EncounterId) -> R {
    cx.run_mut().phase = Phase::Combat;
    combat::start_combat(cx, CombatSetup::Encounter(encounter))
}

/// Continues the room flow after a root if a combat has just ended. Called at the end of every root.
pub fn pump(cx: &mut Cx) -> R {
    if !cx.in_run() {
        return Ok(());
    }
    if cx.lost {
        cx.run_mut().phase = Phase::Finished { victory: false };
        return Ok(());
    }
    let Some(cb) = cx.combat.as_deref() else { return Ok(()) };
    let (ended, victory, gold_bits) = (cb.ended, cb.victory, cb.gold_proportion);
    if !ended || cx.run().phase != Phase::Combat {
        return Ok(());
    }
    if !victory {
        cx.run_mut().phase = Phase::Finished { victory: false };
        return Ok(());
    }
    cx.run_mut().phase = Phase::Room;
    cx.run_mut().last_encounter_state = cx.combat().encounter_state;
    let room = combat::room_info(cx.g);
    let gold_proportion = f32::from_bits(gold_bits);
    let gives = room.encounter.is_none_or(|e| encounter_b(e).should_give_rewards());
    let after = cx.run_mut().after_combat.take().unwrap_or(AfterCombat::RoomRewards);
    // Every player gets their own rewards screen, in slot order; the event's player also gets the
    // event's extra rewards (before the ones added during the fight).
    // MP-APPROX: the screens are shown one after another (the original shows them together).
    let extra = std::mem::take(&mut cx.run_mut().extra_rewards);
    let (event_owner, event_extra) = match &after {
        AfterCombat::Event { owner, extra_rewards, .. } => (Some(*owner), extra_rewards.clone()),
        AfterCombat::RoomRewards => (None, Vec::new()),
    };
    for p in cx.player_ids() {
        let mut mine: Vec<Reward> = if event_owner == Some(p) { event_extra.clone() } else { Vec::new() };
        mine.extend(extra.iter().filter(|(q, _)| *q == p).map(|(_, r)| r.clone()));
        rewards::offer_for_combat_room_end(cx, p, &room, gives, gold_proportion, mine)?;
    }
    match after {
        AfterCombat::RoomRewards => {
            combat::dispose_in(cx);
            proceed_from_room(cx)
        }
        AfterCombat::Event { event, resume, .. } => {
            combat::dispose_in(cx);
            if resume && !cx.lost {
                event::resume(cx, event)?;
                if cx.run().phase == Phase::Room {
                    proceed_from_room(cx)?;
                }
                Ok(())
            } else {
                proceed_from_room(cx)
            }
        }
    }
}

/// `RunManager.ProceedFromTerminalRewardsScreen` for a base room: back to the map, or on to the
/// next act after a boss.
pub fn proceed_from_room(cx: &mut Cx) -> R {
    if cx.lost {
        cx.run_mut().phase = Phase::Finished { victory: false };
        return Ok(());
    }
    if matches!(cx.run().phase, Phase::Finished { .. } | Phase::Combat) {
        return Ok(());
    }
    let at_boss = cx.run().room_type == RoomType::Boss;
    let has_next_point = !travelable_coords(cx.g).is_empty();
    if at_boss && !has_next_point {
        enter_next_act(cx)
    } else {
        cx.run_mut().phase = Phase::Map;
        Ok(())
    }
}

/// `RunManager.EnterNextAct()`
pub fn enter_next_act(cx: &mut Cx) -> R {
    let last = cx.act_index >= cx.run().acts.len() as i32 - 1;
    if last {
        // The Architect: the final event; finishing it wins the run.
        exit_current_rooms(cx);
        cx.run_mut().room_type = RoomType::Event;
        cx.run_mut().phase = Phase::Room;
        visit_event_room(cx, EventId::TheArchitect)?;
        if cx.run().phase == Phase::Room {
            cx.run_mut().phase = Phase::Finished { victory: true };
        }
        Ok(())
    } else {
        let next = cx.act_index + 1;
        enter_act(cx, next)
    }
}

/// `RunState.TotalFloor`
pub fn total_floor_of(g: &Game) -> i32 {
    total_floor(g.run())
}

/// Seed for an event's Rng: `(uint)((int)Seed + slot) + hash(Id.Entry)`.
pub fn event_seed(g: &Game, who: PlayerId, id: EventId) -> u32 {
    g.seed.wrapping_add(who.0 as u32).wrapping_add(deterministic_hash_code(id.slug()) as u32)
}

/// `OneOffSynchronizer.TryHandleSpoilsMap`: extra treasure gold from the Spoils Map quest card.
pub fn treasure_extra_gold(cx: &mut Cx) -> R {
    let Some(point) = current_map_point(cx.g) else { return Ok(()) };
    let has_quest = cx.run().map.as_ref().is_some_and(|m| m.p(point).quests.contains(&CardId::SpoilsMap));
    if !has_quest {
        return Ok(());
    }
    let list: Vec<CardUid> = cx.players.iter().flat_map(|pl| pl.deck.iter()).copied().filter(|c| cx.card(*c).id == CardId::SpoilsMap).collect();
    for c in list {
        card_b(CardId::SpoilsMap).on_quest_complete(cx, c)?;
    }
    Ok(())
}

/// `new SpoilsActMap(runState)` for the current act.
pub fn spoils_act_map(g: &Game) -> crate::map::ActMap {
    crate::map::generate_spoils(g.seed, cur_act(g).id, g.ascension)
}

/// Enters `id` as an event room without travelling (tests and tools).
pub fn debug_enter_event(cx: &mut Cx, id: EventId) -> R {
    exit_current_rooms(cx);
    cx.run_mut().room_type = RoomType::Event;
    cx.run_mut().phase = Phase::Room;
    let info = room_info_for(RoomType::Event);
    hook::before_room_entered(cx, &info)?;
    visit_event_room(cx, id)?;
    if cx.run().phase == Phase::Room {
        proceed_from_room(cx)?;
    }
    Ok(())
}

/// `CombatRoom.AddExtraReward(player, reward)`: an extra reward for player `p` for the combat in
/// progress. Does nothing outside a run (sandbox combats have no rewards).
pub fn add_extra_reward_for(g: &mut Game, p: PlayerId, reward: Reward) {
    let Some(run) = g.run.as_deref_mut() else { return };
    run.extra_rewards.push((p, reward));
}

/// [`add_extra_reward_for`] the first player.
#[deprecated(note = "MP: use add_extra_reward_for(g, player, reward)")]
pub fn add_extra_reward(g: &mut Game, reward: Reward) {
    add_extra_reward_for(g, PlayerId::P0, reward)
}

/// `Player.HasEventPet()`: a relic with `AddsPet` (Byrdpip, Pael's Legion) is owned, or a Byrdonis Egg is in the deck.
pub fn has_event_pet(g: &Game, p: PlayerId) -> bool {
    g.player(p).relics.iter().any(|r| r.id.def().adds_pet) || g.player(p).deck.iter().any(|c| g.card(*c).id == CardId::ByrdonisEgg)
}

/// `RunManager.Abandon()`: the run ends as a loss (`GuaranteeKillAllPlayers`); the phase becomes
/// `Finished` when the room in progress is left (`proceed_from_room`).
pub fn abandon(g: &mut Game) {
    g.lost = true;
}

/// `UnlockState.Characters` with every epoch revealed: `ModelDb.AllCharacters`, in its order.
pub fn unlocked_characters() -> &'static [CharacterId] {
    CHARACTER_ORDER
}

/// `RelicModel.IsBeforeAct3TreasureChest(runState)`
pub fn is_before_act3_treasure_chest(g: &Game) -> bool {
    // `Game::total_floor` mirrors `RunState.TotalFloor` (history length) in a run.
    g.total_floor < 41
}
