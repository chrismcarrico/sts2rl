//! Port of `CombatManager` (turn flow), the mutating parts of `CombatState`, and
//! `PlayerCombatState`'s resource mutators.

use crate::card;
use crate::cmd::{card as card_cmd, card_pile, creature, power};
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, Deferred, LogEvent, R};
use crate::gen::*;
use crate::hooks::RoomInfo;
use crate::monster;
use crate::registry::{card_b, encounter_b, enchantment_b, monster_b, Spawn};
use crate::state::*;
use crate::types::*;

pub const BASE_HAND_DRAW_COUNT: i32 = 5;
const CAP: i32 = 999_999_999;

// ------------------------------------------------------------------ PlayerCombatState

/// `PlayerCombatState.MaxEnergy`
pub fn max_energy(g: &Game, p: PlayerId) -> i32 {
    hook::modify_max_energy(g, p, Dec::from_i32(g.player(p).max_energy)).trunc_i32()
}

/// `PlayerCombatState.LoseEnergy`
pub fn lose_energy(cx: &mut Cx, p: PlayerId, amount: Dec) {
    let before = cx.pc(p).energy;
    let v = (Dec::from_i32(before) - amount).max(Dec::ZERO).min(Dec::from_i32(CAP)).trunc_i32();
    cx.pc_mut(p).energy = v;
    cx.log(LogEvent::EnergyChanged { delta: v - before });
}

/// `PlayerCombatState.GainEnergy`
pub fn gain_energy(cx: &mut Cx, p: PlayerId, amount: Dec) {
    gain_energy_with(cx, p, amount, &[]);
}

/// [`gain_energy`], logged with the models that changed the amount.
pub fn gain_energy_with(cx: &mut Cx, p: PlayerId, amount: Dec, mods: &[ModelRef]) {
    let before = cx.pc(p).energy;
    let v = (Dec::from_i32(before) + amount).max(Dec::ZERO).min(Dec::from_i32(CAP)).trunc_i32();
    cx.pc_mut(p).energy = v;
    cx.log_with(LogEvent::EnergyChanged { delta: v - before }, mods, None);
}

fn set_stars(cx: &mut Cx, p: PlayerId, v: i32) {
    let before = cx.pc(p).stars;
    if before != v {
        cx.pc_mut(p).stars = v;
        cx.history_add(Some(p.creature()), HistoryKind::StarsModified { amount: v - before });
        cx.log(LogEvent::StarsChanged { delta: v - before });
    }
}

/// `PlayerCombatState.LoseStars`
pub fn lose_stars(cx: &mut Cx, p: PlayerId, amount: Dec) {
    let v = (Dec::from_i32(cx.pc(p).stars) - amount).max(Dec::ZERO).trunc_i32();
    set_stars(cx, p, v);
}

/// `PlayerCombatState.GainStars`
pub fn gain_stars(cx: &mut Cx, p: PlayerId, amount: Dec) {
    let v = (Dec::from_i32(cx.pc(p).stars) + amount).max(Dec::ZERO).trunc_i32();
    set_stars(cx, p, v);
}

/// `PlayerCombatState.EndOfTurnCleanup`
fn end_of_turn_cleanup(g: &mut Game, p: PlayerId) {
    for c in g.combat_cards_of(p) {
        g.card_mut(c).end_of_turn_cleanup();
    }
}

// ------------------------------------------------------------------ CombatManager flags

pub fn begin_card_or_potion_effect(g: &mut Game) {
    g.combat_mut().effect_depth += 1;
}
pub fn end_card_or_potion_effect(g: &mut Game) {
    let c = g.combat_mut();
    c.effect_depth = (c.effect_depth - 1).max(0);
}

/// `CombatManager.CheckForEmptyHand(player)`
pub fn check_for_empty_hand(cx: &mut Cx, p: PlayerId) -> R {
    let c = cx.combat();
    if c.in_progress && c.effect_depth == 0 && c.pcs[p.idx()].hand.is_empty() {
        hook::after_hand_emptied(cx, p)?;
    }
    Ok(())
}

/// Every player is dead (`CombatState.Players.All(p => p.Creature.IsDead)`).
pub fn all_players_dead(g: &Game) -> bool {
    g.player_ids().all(|p| g.is_dead(p.creature()))
}

/// `CombatManager.LoseCombat`
pub fn lose_combat(g: &mut Game) {
    if let Some(c) = g.combat.as_deref_mut() {
        c.pending_loss = true;
    }
}

// ------------------------------------------------------------------ CombatState: cards and creatures

/// `CombatState.CreateCard<T>(owner)`
pub fn create_card(g: &mut Game, owner: PlayerId, id: CardId) -> CardUid {
    let mut inst = CardInst::new(id);
    inst.owner = owner;
    let uid = g.alloc_card(inst);
    g.combat_mut().all_cards.push(uid);
    card_b(id).after_created(g, uid);
    uid
}

/// `CombatState.CloneCard(card)`: a pile-less copy registered with the combat.
pub fn clone_card(g: &mut Game, card: CardUid) -> CardUid {
    let mut inst = g.card(card).clone();
    // AfterCloned
    inst.pile = PileType::None;
    inst.current_target = None;
    inst.current_play_index = 0;
    inst.deck_version = None;
    inst.removed = false;
    inst.live = true;
    let uid = g.alloc_card(inst);
    g.combat_mut().all_cards.push(uid);
    uid
}

/// A non-null `SlotName` that is not in `Encounter.Slots` (e.g. the `""` of `GetNextSlot` when
/// every slot is taken): sorts like "no slot", but `CombatManager.AddCreature` still re-sorts.
pub const SLOT_UNLISTED: i8 = -2;

/// The encounter whose `Slots` name this combat's slots.
pub fn slots_encounter(g: &Game) -> Option<EncounterId> {
    let c = g.combat();
    c.encounter.or(c.slot_layout)
}

fn slot_index(g: &Game, slot: Option<&str>) -> i8 {
    match (slot, slots_encounter(g)) {
        (Some(s), Some(e)) => e.def().slots.iter().position(|x| *x == s).map_or(SLOT_UNLISTED, |i| i as i8),
        (Some(_), None) => SLOT_UNLISTED,
        (None, _) => -1,
    }
}

/// `Creature.SetUniqueMonsterHpValue`
fn unique_monster_hp(g: &mut Game, id: MonsterId, side: CombatSide) -> i32 {
    let def = id.def();
    let (min, max) = (g.asc(def.min_hp), g.asc(def.max_hp));
    assert!(min <= max, "{id:?} has min HP {min} greater than its max {max}!");
    let taken: Vec<i32> = g.creatures_on_side(side).iter().map(|c| g.creature(*c).max_hp).collect();
    roll_unique_hp(g, min, max, &taken)
}

fn roll_unique_hp(g: &mut Game, min: i32, max: i32, taken: &[i32]) -> i32 {
    let candidates: Vec<i32> = (min..=max).filter(|v| !taken.contains(v)).collect();
    if candidates.is_empty() {
        g.rng(Stream::Niche).next_int_range(min, max + 1)
    } else {
        g.rng(Stream::Niche).next_item(&candidates).expect("non-empty")
    }
}

/// `Creature.ScaleHpForMultiplayer(hp, encounter, playerCount, actIndex)`: the identity for one player.
// MP-APPROX: the C# body is not preserved; taken as `hp * playerCount` (ignoring the encounter and
// the act) until it can be checked against the original.
pub fn scale_hp_for_multiplayer(g: &Game, hp: Dec, _encounter: Option<EncounterId>) -> Dec {
    let n = g.players.len() as i32;
    if n <= 1 {
        return hp;
    }
    hp * Dec::from_i32(n)
}

/// `CombatState.CreateCreature(monster, side, slot)`: creates the creature (rolling HP) but does
/// not add it to a side yet.
pub fn create_creature(g: &mut Game, id: MonsterId, side: CombatSide, slot: Option<&str>) -> CreatureId {
    g.note_listener(crate::registry::reg().monster_masks[id as usize]);
    let def = id.def();
    let mut hp = g.asc(def.max_hp);
    if side == CombatSide::Enemy {
        // A combat-layout event rolled its enemies' HP when the room was entered.
        let prerolled = match g.run.as_deref_mut() {
            Some(run) if !run.prerolled_monster_hp.is_empty() => Some(run.prerolled_monster_hp.remove(0)),
            _ => None,
        };
        hp = match prerolled {
            Some(v) => v,
            None => unique_monster_hp(g, id, side),
        };
        if g.is_multiplayer() {
            let encounter = g.combat.as_deref().and_then(|c| c.encounter);
            hp = scale_hp_for_multiplayer(g, Dec::from_i32(hp), encounter).trunc_i32();
        }
    }
    let slot = slot_index(g, slot);
    let combat_id = {
        let c = g.combat_mut();
        let v = c.next_combat_id;
        c.next_combat_id += 1;
        v
    };
    g.creatures.push(Creature {
        block: 0,
        hp,
        max_hp: hp,
        side,
        in_combat: true,
        combat_id,
        slot,
        monster: Some(MonsterInst {
            id,
            current: None,
            next_move: None,
            performed_first_move: false,
            performed_at_least_once: false,
            stun_move: None,
            spawned_this_turn: false,
            is_performing_move: false,
            log: Vec::new(),
            stunned_follow_up: None,
            injected_revive: false,
            state: [0; 8],
        }),
        is_player: false,
        player: None,
        is_pet: false,
        pet_owner: None,
        powers: Default::default(),
        monster_max_hp_before_modification: hp,
        hp_display: HpDisplay::Normal,
    });
    let cid = CreatureId((g.creatures.len() - 1) as u16);
    if let Some(e) = g.combat().encounter {
        encounter_b(e).on_creature_spawned(g, cid);
    }
    if side == CombatSide::Enemy && !g.combat().spawned_enemy_types.contains(&id) {
        // `OnCreatureSpawned`: one entry per monster class, not per creature.
        g.combat_mut().spawned_enemy_types.push(id);
        g.combat_mut().spawned_enemy_count += 1;
    }
    cid
}

/// `CombatState.AddCreature`
pub fn state_add_creature(g: &mut Game, c: CreatureId) {
    let side = g.creature(c).side;
    let cb = g.combat_mut();
    let list = if side == CombatSide::Player { &mut cb.allies } else { &mut cb.enemies };
    assert!(!list.contains(&c), "Creature is already in this combat");
    list.push(c);
}

/// `CombatState.RemoveCreature(creature, unattach)`
pub fn state_remove_creature(g: &mut Game, c: CreatureId, unattach: bool) {
    if !g.creature(c).in_combat {
        return;
    }
    let cb = g.combat_mut();
    if let Some(i) = cb.enemies.iter().position(|x| *x == c) {
        cb.enemies.remove(i);
    } else if let Some(i) = cb.allies.iter().position(|x| *x == c) {
        cb.allies.remove(i);
    }
    if unattach {
        g.creature_mut(c).in_combat = false;
    }
}

/// `CombatState.SortEnemiesBySlotName` (`List.Sort(Comparison)` by slot index).
fn sort_enemies_by_slot(g: &mut Game) {
    if g.combat().encounter.is_none() {
        return;
    }
    let mut enemies = std::mem::take(&mut g.combat_mut().enemies);
    {
        let creatures = &g.creatures;
        // `Slots.IndexOf(SlotName)`: -1 for a null or unlisted name.
        let key = |c: &CreatureId| creatures[c.idx()].slot.max(-1);
        crate::dotnet::introsort::sort_by(&mut enemies, |a, b| key(a).cmp(&key(b)));
    }
    g.combat_mut().enemies = enemies;
}

/// `CombatManager.AddCreature`
pub fn manager_add_creature(g: &mut Game, c: CreatureId) {
    if g.creature(c).monster.is_some() {
        monster::set_up_for_combat(g, c);
    }
    // `creature.SlotName != null`
    if g.creature(c).slot != -1 {
        sort_enemies_by_slot(g);
    }
}

/// `CombatManager.RemoveCreature`
pub fn manager_remove_creature(g: &mut Game, c: CreatureId) {
    if let Some(id) = g.creature(c).monster_id() {
        monster_b(id).before_removed_from_room(g, c);
    }
}

/// `CombatManager.AfterCreatureAdded`
pub fn after_creature_added(cx: &mut Cx, c: CreatureId) -> R {
    if cx.creature(c).side == CombatSide::Enemy {
        creature::monster_after_added_to_room(cx, c)?;
    }
    if cx.creature(c).is_enemy() && cx.combat().side == CombatSide::Player && cx.creature(c).in_combat {
        monster::roll_move(cx.g, c);
    }
    Ok(())
}

/// `CombatState.SetEnemyIndex`
pub fn set_enemy_index(g: &mut Game, c: CreatureId, index: usize) {
    let cb = g.combat_mut();
    cb.enemies.retain(|x| *x != c);
    let i = index.min(cb.enemies.len().saturating_sub(1));
    cb.enemies.insert(i, c);
}

/// `EncounterModel.GetNextSlot`: first slot not used by a current enemy, or `""`.
pub fn next_free_slot(g: &Game) -> &'static str {
    let Some(e) = slots_encounter(g) else { return "" };
    let slots = e.def().slots;
    for (i, s) in slots.iter().enumerate() {
        if g.combat().enemies.iter().all(|c| g.creature(*c).slot != i as i8) {
            return s;
        }
    }
    ""
}

// ------------------------------------------------------------------ combat start

/// What to fight: an encounter, or an explicit list of monsters (sandbox/tests).
#[derive(Clone, Debug)]
pub enum CombatSetup {
    Encounter(EncounterId),
    Monsters(Vec<Spawn>),
    /// Monsters in slots of the given encounter, which is otherwise not part of the combat.
    Layout(EncounterId, Vec<Spawn>),
}

fn new_combat(encounter: Option<EncounterId>, room_type: RoomType, players: usize) -> Combat {
    Combat {
        encounter,
        slot_layout: None,
        room_type,
        allies: Vec::new(),
        enemies: Vec::new(),
        escaped: Vec::new(),
        next_combat_id: 0,
        next_play_serial: 0,
        last_attack_serial: 0,
        round: 1,
        side: CombatSide::Player,
        powers: Vec::new(),
        pcs: (0..players).map(|_| PlayerCombat::default()).collect(),
        all_cards: Vec::new(),
        turn_number: 1,
        phase: TurnPhase::None,
        next_orb_uid: 0,
        in_progress: false,
        is_starting: false,
        pending_loss: false,
        is_enemy_turn_started: false,
        taking_extra_turn: false,
        effect_depth: 0,
        history: History::default(),
        encounter_state: [0; 4],
        spawned_enemy_count: 0,
        spawned_enemy_types: Vec::new(),
        gold_proportion: 1.0f32.to_bits(),
        ended: false,
        victory: false,
    }
}

pub fn room_info(g: &Game) -> RoomInfo {
    let c = g.combat();
    RoomInfo { room_type: c.room_type, encounter: c.encounter, is_combat: true }
}

/// `CombatRoom.StartCombat` + `CombatManager.SetUpCombat` + `StartCombatInternal`:
/// builds the combat and runs it up to the first player decision.
pub fn start_combat(cx: &mut Cx, setup: CombatSetup) -> R {
    let (encounter, room_type) = match &setup {
        CombatSetup::Encounter(e) => (Some(*e), e.def().room),
        CombatSetup::Monsters(_) | CombatSetup::Layout(..) => (None, RoomType::Monster),
    };
    // Drop anything left over from a previous combat.
    dispose_in(cx);
    let players = cx.g.players.len();
    cx.g.combat = Some(Box::new(new_combat(encounter, room_type, players)));
    if let CombatSetup::Layout(layout, _) = &setup {
        cx.combat_mut().slot_layout = Some(*layout);
    }
    // Fields the caller set on the mutable encounter before the combat (events).
    if let Some(state) = cx.g.run.as_deref_mut().and_then(|r| r.pending_encounter_state.take()) {
        cx.combat_mut().encounter_state = state;
    }
    // CombatState.AddPlayer, for every player in slot order.
    {
        let n = cx.players.len();
        let cb = cx.combat_mut();
        cb.next_combat_id = n as u32;
        for k in 0..n {
            cb.allies.push(CreatureId(k as u16));
        }
        for k in 0..n {
            let p = cx.creature_mut(CreatureId(k as u16));
            p.in_combat = true;
            p.combat_id = k as u32;
        }
    }
    // Encounter.GenerateMonstersWithSlots
    let spawns: Vec<Spawn> = match setup {
        CombatSetup::Encounter(e) => {
            let seed = (cx.seed as i32).wrapping_add(cx.total_floor).wrapping_add(crate::dotnet::hash::deterministic_hash_code(e.slug())) as u32;
            let mut rng = crate::dotnet::Rng::new(seed);
            crate::coverage::hit(crate::coverage::Kind::Encounter, e as usize);
            encounter_b(e).generate_monsters(cx.g, &mut rng)
        }
        CombatSetup::Monsters(v) | CombatSetup::Layout(_, v) => v,
    };
    for s in &spawns {
        let c = create_creature(cx.g, s.monster, CombatSide::Enemy, s.slot);
        {
            let m = cx.monster_mut(c);
            m.state[0] = s.setup[0];
            m.state[1] = s.setup[1];
        }
        state_add_creature(cx.g, c);
    }
    // CombatManager.SetUpCombat
    cx.combat_mut().is_starting = true;
    // MP-APPROX: each player is set up in turn, in slot order.
    for p in cx.player_ids() {
        {
            // Player.ResetCombatState: a fresh PlayerCombatState.
            let slots = cx.player(p).base_orb_slots;
            cx.pc_mut(p).orb_capacity = slots;
        }
        // Player.PopulateCombatState
        let deck: Vec<CardUid> = cx.player(p).deck.clone();
        for d in deck {
            let c = clone_card(cx.g, d);
            cx.card_mut(c).deck_version = Some(d);
            card_pile::pile_add_internal(cx.g, c, PileType::Draw, -1);
        }
        {
            // CardPile.RandomizeOrderInternal
            let mut pile = std::mem::take(&mut cx.pc_mut(p).draw);
            cx.rng(Stream::Shuffle).shuffle(&mut pile);
            cx.pc_mut(p).draw = pile;
            hook::modify_shuffle_order(cx, p, true)?;
        }
    }
    for c in cx.all_creatures() {
        manager_add_creature(cx.g, c);
    }
    cx.log(LogEvent::CombatStarted);
    // CombatRoom: Hook.AfterRoomEntered
    let room = room_info(cx.g);
    hook::after_room_entered(cx, &room)?;
    // StartCombatInternal
    for c in cx.all_creatures() {
        after_creature_added(cx, c)?;
    }
    {
        let cb = cx.combat_mut();
        cb.in_progress = true;
        cb.is_starting = false;
    }
    first_turn(cx)
}

/// The end of `StartCombatInternal`: `Hook.BeforeCombatStart` and the first `StartTurn`. The
/// original pauses the action executor before these (`ActionExecutor.Pause()`) and lets it go on
/// when the first play phase begins, so a hook action queued in between (a listener of a hook
/// that does not wait for its choice) only starts then.
#[doc(hidden)]
pub fn first_turn(cx: &mut Cx) -> R {
    let was = cx.x.parking.enabled;
    cx.x.parking.enabled |= cx.x.parking.resumable;
    hook::before_combat_start(cx)?;
    start_turn(cx)?;
    cx.x.parking.enabled = was;
    Ok(())
}

// ------------------------------------------------------------------ turn flow

/// `Creature.ClearBlock` via `AfterTurnStart`
fn creature_after_turn_start(cx: &mut Cx, c: CreatureId, side: CombatSide) -> R {
    if side == CombatSide::Player && cx.creature(c).is_player && cx.combat().turn_number == 1 {
        return Ok(());
    }
    match hook::should_clear_block(cx.g, c) {
        Ok(()) => cx.creature_mut(c).block = 0,
        Err(preventer) => hook::after_preventing_block_clear(cx, preventer, c)?,
    }
    Ok(())
}

/// `CombatManager.StartTurn`
pub fn start_turn(cx: &mut Cx) -> R {
    if !hook::in_progress(cx.g) {
        return Ok(());
    }
    cx.combat_mut().phase = TurnPhase::None;
    let side = cx.combat().side;
    if side == CombatSide::Player {
        // `_playersReadyToEndTurn.Clear()` at every player `StartTurn`.
        for pc in cx.combat_mut().pcs.iter_mut() {
            pc.ready_to_end_turn = false;
        }
    }
    let is_extra = cx.combat().taking_extra_turn;
    // MP-APPROX: an extra turn is taken by every player.
    let mut creatures: Vec<CreatureId> = if side == CombatSide::Player && is_extra { cx.player_creatures() } else { cx.creatures_on_side(side).to_vec() };
    let player_starting = side == CombatSide::Player;
    {
        let (round, s) = (cx.combat().round, side);
        cx.log(LogEvent::TurnStarted { side: s, round });
    }
    for &c in &creatures {
        // Creature.BeforeTurnStart
        let uids: Vec<PowerUid> = cx.creature(c).powers.to_vec();
        for u in uids {
            let p = &mut cx.combat_mut().powers[u.idx()];
            p.amount_on_turn_start = p.amount;
        }
    }
    hook::before_side_turn_start(cx, side, &creatures)?;
    if side == CombatSide::Player {
        cx.combat_mut().phase = TurnPhase::Start;
        if !is_extra {
            for e in cx.enemies() {
                // Creature.PrepareForNextTurn
                monster::roll_move(cx.g, e);
            }
        }
    }
    for &c in &creatures {
        creature_after_turn_start(cx, c, side)?;
    }
    for &c in &creatures {
        hook::after_block_cleared(cx, c)?;
    }
    cx.x.deferred_done = false;
    if player_starting {
        // In the live game a choice raised here lets the rest of StartTurn proceed first.
        // The snapshot travels with the deferred stage and comes back if no choice paused the flow.
        // Each player's setup in slot order; a choice raised in one lets the others' run first.
        let n = cx.players.len() as u8;
        for k in 0..n {
            cx.x.on_pause = Some(Deferred::RestOfStartTurn(std::mem::take(&mut creatures), k + 1));
            let r = setup_player_turn(cx, PlayerId(k));
            if let Some(Deferred::RestOfStartTurn(c, _)) = cx.x.on_pause.take() {
                creatures = c;
            }
            r?;
            if cx.x.deferred_done {
                break;
            }
        }
    }
    if !cx.x.deferred_done {
        rest_of_start_turn(cx, &creatures)?;
    }
    cx.x.deferred_done = false;
    if !hook::in_progress(cx.g) {
        return Ok(());
    }
    if side == CombatSide::Player {
        if all_players_dead(cx.g) {
            check_win_condition(cx)?;
            return Ok(());
        }
        // RunAutoPrePlayPhase
        cx.combat_mut().phase = TurnPhase::AutoPrePlay;
        for p in cx.player_ids() {
            if cx.is_alive(p.creature()) || !cx.is_multiplayer() {
                hook::after_auto_pre_play_phase_entered(cx, p)?;
            }
        }
        if let Some(cb) = cx.combat.as_deref_mut() {
            cb.phase = TurnPhase::Play;
        }
        check_win_condition(cx)?;
        if hook::in_progress(cx.g) {
            cx.combat_mut().is_enemy_turn_started = false;
        }
        Ok(())
    } else {
        cx.combat_mut().is_enemy_turn_started = true;
        check_win_condition(cx)?;
        if hook::in_progress(cx.g) {
            execute_enemy_turn(cx)?;
        }
        Ok(())
    }
}

/// The part of `StartTurn` that follows `SetupPlayerTurn`: `Hook.AfterSideTurnStart`, orb
/// turn-start triggers and (when it runs early, ahead of a pending choice) the win check.
///
/// `creatures` is `creaturesStartingTurn`, captured once at the top of `StartTurn`: a creature
/// that joined the side since then is not a participant.
#[doc(hidden)]
pub fn rest_of_start_turn(cx: &mut Cx, creatures: &[CreatureId]) -> R {
    let side = cx.combat().side;
    hook::after_side_turn_start(cx, side, creatures)?;
    if side == CombatSide::Player {
        for p in cx.player_ids() {
            if hook::in_progress(cx.g) {
                crate::orbs::after_turn_start(cx, p)?;
            }
        }
    }
    Ok(())
}

/// Runs a stage early because a hook-context choice paused the flow that precedes it.
pub fn run_deferred(cx: &mut Cx, d: Deferred) -> R {
    match d {
        Deferred::RestOfStartTurn(creatures, next_player) => {
            // The players whose setup had not begun yet, then the rest of the turn start.
            for k in next_player..cx.players.len() as u8 {
                setup_player_turn(cx, PlayerId(k))?;
            }
            rest_of_start_turn(cx, &creatures)?;
            check_win_condition(cx)?;
            cx.x.deferred_done = true;
            Ok(())
        }
        Deferred::RestOfHook => hook::rest_of_joined(cx),
    }
}

/// `CombatManager.SetupPlayerTurn(player)`
fn setup_player_turn(cx: &mut Cx, p: PlayerId) -> R {
    if cx.is_dead(p.creature()) {
        return Ok(());
    }
    // What changed the max energy is logged with the refill (Ectoplasm, Philosopher's Stone, ...).
    let (max, max_mods) = hook::modify_max_energy_mods(cx.g, p, Dec::from_i32(cx.g.player(p).max_energy));
    let max = max.trunc_i32();
    if hook::should_player_reset_energy(cx.g, p) {
        let before = cx.pc(p).energy;
        cx.pc_mut(p).energy = max;
        cx.log_with(LogEvent::EnergyChanged { delta: max - before }, &max_mods, None);
    } else {
        cx.pc_mut(p).energy += max;
        cx.log_with(LogEvent::EnergyChanged { delta: max }, &max_mods, None);
    }
    hook::after_energy_reset(cx, p)?;
    hook::before_hand_draw(cx, p)?;
    let (mut hand_draw, mods) = hook::modify_hand_draw(cx.g, p, Dec::from_i32(BASE_HAND_DRAW_COUNT));
    hook::after_modifying_hand_draw(cx, &mods)?;
    if !mods.is_empty() {
        cx.log_with(LogEvent::HandDraw { player: p, count: hand_draw.trunc_i32() }, &mods, None);
    }
    if cx.combat().turn_number == 1 {
        let pile: Vec<CardUid> = cx.pc(p).draw.clone();
        let bottom: Vec<CardUid> = pile
            .iter()
            .copied()
            .filter(|&c| cx.card(c).enchant.as_ref().is_some_and(|e| enchantment_b(e.id).should_start_at_bottom_of_draw_pile()))
            .collect();
        for &c in &bottom {
            // CardPile.MoveToBottomInternal
            let d = &mut cx.pc_mut(p).draw;
            d.retain(|x| *x != c);
            d.push(c);
        }
        let pile: Vec<CardUid> = cx.pc(p).draw.clone();
        let innate: Vec<CardUid> = pile.iter().copied().filter(|&c| card::has_keyword(cx.g, c, Keywords::INNATE) && !bottom.contains(&c)).collect();
        for &c in &innate {
            // CardPile.MoveToTopInternal
            let d = &mut cx.pc_mut(p).draw;
            d.retain(|x| *x != c);
            d.insert(0, c);
        }
        hand_draw = hand_draw.max(Dec::from_i32(innate.len() as i32));
        hand_draw = hand_draw.min(Dec::from_i32(MAX_CARDS_IN_HAND as i32));
    }
    card_pile::draw(cx, p, hand_draw, true)?;
    hook::after_player_turn_start(cx, p)
}

/// `CombatManager.SwitchSides`
fn switch_sides(g: &mut Game) {
    let extra = g.combat().taking_extra_turn;
    let cb = g.combat_mut();
    if cb.side == CombatSide::Player && !extra {
        cb.side = CombatSide::Enemy;
    } else {
        cb.side = CombatSide::Player;
        if !extra {
            cb.round += 1;
        }
        cb.turn_number += 1;
    }
    for c in g.all_creatures() {
        // Creature.OnSideSwitch
        if let Some(m) = g.creature_mut(c).monster.as_mut() {
            m.spawned_this_turn = false;
        }
    }
}

/// The end of the players' turn once every living player is ready: phase one, phase two, the
/// enemy turn and the start of the next player turn.
// MP-APPROX: with several players, the end-of-turn phases run once every player is ready (a
// player can still back out until then), for all players together, in slot order.
pub fn end_player_turn(cx: &mut Cx) -> R {
    if !hook::in_progress(cx.g) {
        return Ok(());
    }
    for pc in cx.combat_mut().pcs.iter_mut() {
        pc.ready_to_end_turn = false;
    }
    end_player_turn_phase_one(cx)?;
    if hook::in_progress(cx.g) {
        // ReadyToBeginEnemyTurnAction -> AfterAllPlayersReadyToBeginEnemyTurn
        end_player_turn_phase_two(cx)?;
        switch_from_player_to_enemy_side(cx)?;
    }
    Ok(())
}

/// `CombatManager.EndPlayerTurnPhaseOneInternal`
fn end_player_turn_phase_one(cx: &mut Cx) -> R {
    assert!(cx.combat().side == CombatSide::Player, "EndPlayerTurn called while the current side is not the player's");
    cx.combat_mut().phase = TurnPhase::AutoPostPlay;
    for p in cx.player_ids() {
        hook::after_auto_post_play_phase_entered(cx, p)?;
    }
    cx.combat_mut().phase = TurnPhase::End;
    let players = cx.player_creatures();
    hook::before_turn_end(cx, CombatSide::Player, &players)?;
    if check_win_condition(cx)? {
        return Ok(());
    }
    for p in cx.player_ids() {
        do_turn_end(cx, p)?;
    }
    for p in cx.player_ids() {
        hook::before_flush(cx, p)?;
    }
    check_win_condition(cx)?;
    Ok(())
}

/// `CombatManager.DoTurnEnd`
fn do_turn_end(cx: &mut Cx, p: PlayerId) -> R {
    crate::orbs::before_turn_end(cx, p)?;
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    let hand: Vec<CardUid> = cx.pc(p).hand.clone();
    let mut turn_end_cards = Vec::new();
    let mut ethereal = Vec::new();
    for c in hand {
        let id = cx.card(c).id;
        if card_b(id).has_turn_end_in_hand_effect(cx.g, c) {
            turn_end_cards.push(c);
        } else if card::has_keyword(cx.g, c, Keywords::ETHEREAL) && hook::should_ethereal_trigger(cx.g, c) {
            ethereal.push(c);
        }
    }
    for c in ethereal {
        card_cmd::exhaust(cx, c, true)?;
    }
    for c in turn_end_cards {
        card::on_turn_end_in_hand_wrapper(cx, c)?;
    }
    Ok(())
}

/// `CombatManager.EndPlayerTurnPhaseTwoInternal`
fn end_player_turn_phase_two(cx: &mut Cx) -> R {
    for p in cx.player_ids() {
        flush_player_hand(cx, p)?;
    }
    if cx.in_combat() {
        let players = cx.player_creatures();
        hook::after_turn_end(cx, CombatSide::Player, &players)?;
    }
    Ok(())
}

/// `CombatManager.FlushPlayerHand(player)`
fn flush_player_hand(cx: &mut Cx, p: PlayerId) -> R {
    if cx.is_dead(p.creature()) {
        return Ok(());
    }
    let should_flush = hook::should_flush(cx.g, p);
    let mut to_flush = Vec::new();
    let mut to_retain = Vec::new();
    for c in cx.pc(p).hand.clone() {
        if !should_flush || card::should_retain_this_turn(cx.g, c) {
            to_retain.push(c);
        } else {
            to_flush.push(c);
        }
    }
    if !to_flush.is_empty() {
        card_pile::add_many(cx, &to_flush, PileType::Discard, CardPilePosition::Bottom, None)?;
    }
    hook::after_flush(cx, p, &to_flush, &to_retain)?;
    end_of_turn_cleanup(cx.g, p);
    Ok(())
}

/// `CombatManager.SwitchFromPlayerToEnemySide`
// MP-APPROX: any player asking for an extra turn gives one to all players.
fn switch_from_player_to_enemy_side(cx: &mut Cx) -> R {
    let takers: Vec<PlayerId> = cx.player_ids().filter(|&p| hook::should_take_extra_turn(cx.g, p)).collect();
    let extra = !takers.is_empty();
    cx.combat_mut().taking_extra_turn = extra;
    switch_sides(cx.g);
    for p in takers {
        hook::after_taking_extra_turn(cx, p)?;
    }
    start_turn(cx)
}

/// `CombatManager.ExecuteEnemyTurn`
fn execute_enemy_turn(cx: &mut Cx) -> R {
    if !hook::in_progress(cx.g) {
        return Ok(());
    }
    for e in cx.enemies() {
        if cx.contains_creature(e) {
            // Creature.TakeTurn
            if !cx.monster(e).spawned_this_turn {
                monster::perform_move(cx, e)?;
            }
            check_win_condition(cx)?;
            if !hook::in_progress(cx.g) {
                return Ok(());
            }
        }
    }
    end_enemy_turn(cx)
}

/// `CombatManager.EndEnemyTurn`
fn end_enemy_turn(cx: &mut Cx) -> R {
    if !hook::in_progress(cx.g) {
        return Ok(());
    }
    assert!(cx.combat().side == CombatSide::Enemy, "EndEnemyTurn called while the current side is not the enemy's");
    // EndEnemyTurnInternal
    let enemies: Vec<CreatureId> = cx.creatures_on_side(CombatSide::Enemy).to_vec();
    hook::before_turn_end(cx, CombatSide::Enemy, &enemies)?;
    for p in cx.player_ids() {
        end_of_turn_cleanup(cx.g, p);
    }
    hook::after_turn_end(cx, CombatSide::Enemy, &enemies)?;
    check_win_condition(cx)?;
    if cx.in_combat() && hook::in_progress(cx.g) && !hook::is_ending(cx.g) {
        switch_sides(cx.g);
        start_turn(cx)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ combat end

/// `CombatManager.CheckWinCondition`: returns true if the combat ended.
pub fn check_win_condition(cx: &mut Cx) -> R<bool> {
    let Some(cb) = cx.combat.as_deref() else { return Ok(true) };
    if cb.ended {
        return Ok(true);
    }
    if cb.pending_loss {
        // ProcessPendingLoss
        let cb = cx.combat_mut();
        cb.pending_loss = false;
        cb.in_progress = false;
        cb.ended = true;
        cb.victory = false;
        cx.log(LogEvent::CombatEnded { victory: false });
        return Ok(true);
    }
    if hook::is_ending(cx.g) {
        end_combat_internal(cx)?;
        return Ok(true);
    }
    Ok(false)
}

/// `CombatManager.EndCombatInternal` (victory).
fn end_combat_internal(cx: &mut Cx) -> R {
    let room = room_info(cx.g);
    {
        let cb = cx.combat_mut();
        cb.in_progress = false;
        cb.phase = TurnPhase::None;
        cb.taking_extra_turn = false;
        cb.ended = true;
        cb.victory = true;
    }
    // Player.ReviveBeforeCombatEnd, for every player.
    for p in cx.player_ids() {
        if cx.is_dead(p.creature()) {
            creature::heal(cx, p.creature(), Dec::ONE)?;
        }
    }
    hook::after_combat_end(cx, &room)?;
    retire_history(cx);
    cx.combat_mut().history.entries.clear();
    // CombatRoom.OnCombatEnded
    if let Some(e) = room.encounter {
        let p = encounter_b(e).gold_proportion(cx.g);
        cx.combat_mut().gold_proportion = p.to_bits();
    }
    // Player.AfterCombatEnd, for every player.
    for p in cx.player_ids() {
        creature::remove_all_powers_except(cx, p.creature(), &[]);
    }
    for pc in cx.combat_mut().pcs.iter_mut() {
        for p in ALL_PILES {
            pc.pile_mut(p).clear();
        }
        pc.pets.clear();
    }
    let all: Vec<CardUid> = cx.combat().all_cards.clone();
    for c in all {
        if cx.card(c).live {
            cx.card_mut(c).pile = PileType::None;
        }
    }
    for p in cx.player_ids() {
        cx.creature_mut(p.creature()).block = 0;
    }
    hook::after_combat_victory(cx, &room)?;
    cx.log(LogEvent::CombatEnded { victory: true });
    Ok(())
}

/// `EncounterModel.CalculateGoldProportion` default: `1 - escaped / spawned`.
pub fn default_gold_proportion(g: &Game) -> f32 {
    let c = g.combat();
    1.0f32 - c.escaped.len() as f32 / c.spawned_enemy_count as f32
}

/// `CombatManager.Reset` / `CombatRoom.Exit`: releases everything the combat owned.
/// The combat history is about to be discarded: keeps the part that the running root's snapshot
/// was taken without (`Exec::hist_base`).
pub fn retire_history(cx: &mut Cx) {
    if let (Some((n, m)), None) = (cx.x.hist_base, &cx.x.hist_prefix) {
        if let Some(c) = cx.g.combat.as_deref() {
            cx.x.hist_prefix = Some(History { entries: c.history.entries[..n].to_vec(), attack_results: c.history.attack_results[..m].to_vec() });
        }
    }
}

/// [`dispose`] from inside a root.
pub fn dispose_in(cx: &mut Cx) {
    retire_history(cx);
    dispose(cx.g);
}

pub fn dispose(g: &mut Game) {
    let Some(cb) = g.combat.take() else { return };
    for c in &cb.all_cards {
        g.free_card(*c);
    }
    let n = g.players.len();
    g.creatures.truncate(n);
    for p in &mut g.creatures {
        p.in_combat = false;
        p.powers.clear();
        p.block = 0;
    }
}

// ------------------------------------------------------------------ player actions

/// `PlayCardAction.ExecuteAction` followed by the executor's win check.
/// Returns false if the play was cancelled (card not in hand, unplayable or bad target).
pub fn play_card_action(cx: &mut Cx, card_uid: CardUid, target: Option<CreatureId>) -> R<bool> {
    if cx.card(card_uid).pile != PileType::Hand {
        return Ok(false);
    }
    if !card::can_play(cx.g, card_uid) || !card::is_valid_target(cx.g, card_uid, target) {
        return Ok(false);
    }
    let (energy, stars) = card::spend_resources(cx, card_uid)?;
    let resources = ResourceInfo { energy_spent: energy, energy_value: energy, stars_spent: stars, star_value: stars };
    card::on_play_wrapper(cx, card_uid, target, false, resources)?;
    check_win_condition(cx)?;
    Ok(true)
}

/// Applies a power directly (tests and sandbox setup).
pub fn debug_apply_power(cx: &mut Cx, id: PowerId, target: CreatureId, amount: i32) -> R {
    power::apply(cx, id, target, Dec::from_i32(amount), None, None)?;
    Ok(())
}

/// Every living player has called `PlayerCmd.EndTurn` (a dead player counts as ready, as long as
/// someone is alive and ready).
pub fn all_players_ready(g: &Game) -> bool {
    let Some(c) = g.combat.as_deref() else { return false };
    let mut any = false;
    for p in g.player_ids() {
        if c.pcs[p.idx()].ready_to_end_turn {
            any = true;
        } else if g.is_alive(p.creature()) {
            return false;
        }
    }
    any
}

/// Ends the turn if `PlayerCmd.EndTurn` has now been called by every living player (the C# marks
/// each player ready and the turn ends when the action queue drains).
pub fn end_turn_if_requested(cx: &mut Cx) -> R {
    // The next turn's start can request another end of turn (e.g. an auto-played Void Form).
    let mut guard = 0;
    while cx.combat.as_deref().is_some_and(|c| c.in_progress && !c.ended && c.phase == TurnPhase::Play && c.side == CombatSide::Player) && all_players_ready(cx.g) {
        end_player_turn(cx)?;
        guard += 1;
        assert!(guard < 1000, "endless end-of-turn requests");
    }
    Ok(())
}

/// `EventModel.GenerateInternalCombatState` for a combat-layout event: the encounter's monsters
/// are created (and their HP rolled on the `Niche` stream) when the event room is entered, long
/// before the fight, which then reuses them. Returns the rolled HP values in spawn order.
pub fn preroll_encounter_hp(g: &mut Game, e: EncounterId) -> Vec<i32> {
    let seed = (g.seed as i32).wrapping_add(g.total_floor).wrapping_add(crate::dotnet::hash::deterministic_hash_code(e.slug())) as u32;
    let mut rng = crate::dotnet::Rng::new(seed);
    crate::coverage::hit(crate::coverage::Kind::Encounter, e as usize);
    let spawns = encounter_b(e).generate_monsters(g, &mut rng);
    let mut rolled: Vec<i32> = Vec::new();
    for s in &spawns {
        let def = s.monster.def();
        let (min, max) = (g.asc(def.min_hp), g.asc(def.max_hp));
        let hp = roll_unique_hp(g, min, max, &rolled);
        rolled.push(hp);
    }
    rolled
}
