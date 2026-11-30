//! Port of `MegaCrit.Sts2.Core.Hooks.Hook`: one function per static dispatcher.
//!
//! Listener order, snapshot timing and the combat-ending guard follow the C# exactly:
//! - `G`  = `IterateCombatHookListeners` (yields nothing once combat is over or ending, unless starting)
//! - `C`  = `combatState.IterateHookListeners()` (no guard)
//! - `RC` = `runState.IterateHookListeners(combatState)`: deck cards first, then the combat's
//!          listeners (snapshotted only after the deck stage has run)
//! - `RN` = `runState.IterateHookListeners(null)`: deck cards, relics, potions

use smallvec::SmallVec;

use crate::cmd::attack::AttackCommand;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::hooks::*;
use crate::registry::*;
use crate::state::*;
use crate::types::*;

pub type Modifiers = SmallVec<[ModelRef; 4]>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    G,
    C,
    RC,
    RN,
}

/// `CombatManager.IsEnding`
pub fn is_ending(g: &Game) -> bool {
    let Some(c) = g.combat.as_deref() else { return false };
    if !c.in_progress {
        return false;
    }
    if c.pending_loss {
        return true;
    }
    if c.enemies.iter().any(|&e| g.creature(e).is_alive() && is_primary_enemy(g, e)) {
        return false;
    }
    if should_stop_combat_from_ending(g) {
        return false;
    }
    true
}

/// `CombatManager.IsOverOrEnding`
pub fn is_over_or_ending(g: &Game) -> bool {
    if !is_ending(g) {
        return !g.combat.as_deref().is_some_and(|c| c.in_progress);
    }
    true
}

/// `CombatManager.IsInProgress`
#[inline]
pub fn in_progress(g: &Game) -> bool {
    g.combat.as_deref().is_some_and(|c| c.in_progress)
}

/// `Creature.IsSecondaryEnemy`
pub fn is_secondary_enemy(g: &Game, c: CreatureId) -> bool {
    let cr = g.creature(c);
    if cr.side != CombatSide::Enemy {
        return false;
    }
    let Some(combat) = g.combat.as_deref() else { return false };
    if cr.powers.is_empty() {
        return false;
    }
    // A compact per-power flag table: this runs on nearly every hook dispatch.
    static SECONDARY: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let table = SECONDARY.get_or_init(|| PowerId::ALL.iter().map(|p| p.def().secondary_enemy).collect());
    cr.powers.iter().any(|p| table[combat.powers[p.idx()].id as usize])
}

/// `Creature.IsPrimaryEnemy`
pub fn is_primary_enemy(g: &Game, c: CreatureId) -> bool {
    g.creature(c).side == CombatSide::Enemy && !is_secondary_enemy(g, c)
}

#[inline]
fn stage_count(scope: Scope) -> u8 {
    if scope == Scope::RC {
        2
    } else {
        1
    }
}

/// The position in the slot-reuse log at the time a listener snapshot is taken: a card that is
/// given the arena slot of a card from the snapshot later on is not one of its listeners.
#[inline(always)]
fn card_epoch(g: &Game) -> u32 {
    g.reused_cards.0.len() as u32
}

/// The listeners of one stage. Nearly every dispatch finds that no model which has ever been in
/// this game implements the hook; that case is inlined at the call site and builds nothing.
#[inline(always)]
fn stage_listeners(g: &Game, scope: Scope, stage: u8, hook: HookId) -> Listeners {
    if !(g.other_hooks.has(hook) || g.card_hooks.has(hook)) {
        #[cfg(debug_assertions)]
        {
            let mut out = Listeners::new();
            stage_listeners_walk(g, scope, stage, hook, &mut out);
            assert!(out.is_empty(), "listener summary mask missed {:?} for {:?}", out, hook);
        }
        return Listeners::new();
    }
    stage_listeners_full(g, scope, stage, hook)
}

#[inline(never)]
fn stage_listeners_full(g: &Game, scope: Scope, stage: u8, hook: HookId) -> Listeners {
    let mut out = Listeners::new();
    stage_listeners_walk(g, scope, stage, hook, &mut out);
    out
}

fn stage_listeners_walk(g: &Game, scope: Scope, stage: u8, hook: HookId, out: &mut Listeners) {
    let out: &mut Listeners = out;
    match (scope, stage) {
        (Scope::G, _) => {
            let Some(c) = g.combat.as_deref() else { return };
            if is_over_or_ending(g) && !c.is_starting {
                return;
            }
            combat_listeners(g, hook, out);
        }
        (Scope::C, _) => combat_listeners(g, hook, out),
        (Scope::RC, 0) => run_listeners(g, hook, !g.in_combat(), out),
        (Scope::RC, _) => combat_listeners(g, hook, out),
        (Scope::RN, _) => run_listeners(g, hook, true, out),
    }
}

/// Invokes hook `$hook` on listener `$l`, routing to the behaviour table of its kind.
macro_rules! call_hook {
    ($g:expr, $l:expr, $hook:ident ( $($a:expr),* )) => {
        match $l {
            ModelRef::Power(p) => { let id = $g.power(p).id; $crate::registry::power_b(id).$hook($g, p $(, $a)*) }
            ModelRef::Monster(c) => { let id = $g.creature(c).monster.as_ref().expect("monster").id; $crate::registry::monster_b(id).$hook($g, c $(, $a)*) }
            ModelRef::Relic(r) => { let id = $g.relic(r).expect("relic").id; $crate::registry::relic_b(id).$hook($g, r $(, $a)*) }
            ModelRef::Potion(p) => { let id = $g.potion_inst(p).expect("potion").id; $crate::registry::potion_b(id).$hook($g, p $(, $a)*) }
            ModelRef::Orb(o) => { let id = $g.orb_inst(o).expect("orb").id; $crate::registry::orb_b(id).$hook($g, o $(, $a)*) }
            ModelRef::Card(c) => { let id = $g.card(c).id; $crate::coverage::passive_card(id); $crate::registry::card_b(id).$hook($g, c $(, $a)*) }
            ModelRef::Affliction(c) => { let id = $g.card(c).afflict.as_ref().expect("affliction").id; $crate::registry::affliction_b(id).$hook($g, c $(, $a)*) }
            ModelRef::Enchantment(c) => { let id = $g.card(c).enchant.as_ref().expect("enchantment").id; $crate::registry::enchantment_b(id).$hook($g, c $(, $a)*) }
        }
    };
}
pub(crate) use call_hook;

/// [`call_hook!`] for a mutating hook: what the listener logs is attributed to it.
macro_rules! call_attributed {
    ($cx:expr, $l:expr, $hook:ident ( $($a:expr),* )) => {{
        let l = $l;
        let entered = $cx.cause_enter(l);
        let r = $crate::dispatch::call_hook!($cx, l, $hook($($a),*));
        $cx.cause_leave(entered);
        r
    }};
}
pub(crate) use call_attributed;

/// Notification dispatch: every listener in order.
macro_rules! notify {
    ($cx:ident, $scope:ident, $hook:ident ( $($a:expr),* )) => {{
        for stage in 0..stage_count(Scope::$scope) {
            let ls = stage_listeners($cx.g, Scope::$scope, stage, HookId::$hook);
            let epoch = card_epoch($cx.g);
            for l in ls {
                if still_listening_at($cx.g, l, epoch) {
                    let entered = $cx.cause_enter(l);
                    let r = call_hook!($cx, l, $hook($($a),*));
                    $cx.cause_leave(entered);
                    r?;
                }
            }
        }
    }};
}

/// Notification dispatch for the hooks whose dispatcher does not wait for a listener that asks for a
/// choice (`AssignTaskAndWaitForPauseOrCompletion` without `WaitForCompletion`); see `exec::Parking`.
macro_rules! notify_parkable {
    ($cx:ident, $scope:ident, $hook:ident ( $($a:expr),* )) => {{
        if !$cx.x.parking.enabled {
            notify!($cx, $scope, $hook($($a),*));
        } else {
            for stage in 0..stage_count(Scope::$scope) {
                let ls = stage_listeners($cx.g, Scope::$scope, stage, HookId::$hook);
                let epoch = card_epoch($cx.g);
                for l in ls {
                    if still_listening_at($cx.g, l, epoch) {
                        $cx.park_enter();
                        let entered = $cx.cause_enter(l);
                        let r = call_hook!($cx, l, $hook($($a),*));
                        $cx.cause_leave(entered);
                        $cx.park_leave(r)?;
                    }
                }
            }
        }
    }};
}

/// A dispatcher that gives every listener its own `HookPlayerChoiceContext` and awaits them all
/// together (`tasksToAwait` + `Task.WhenAll`): a listener that stops at a choice does not hold up
/// the listeners after it, which run before the choice is answered.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum JoinedHook {
    BeforeFlush(PlayerId),
    BeforeTurnEnd(CombatSide, Vec<CreatureId>),
    AfterTurnEnd(CombatSide, Vec<CreatureId>),
}

impl JoinedHook {
    fn hook_id(&self, pass: u8) -> HookId {
        match (self, pass) {
            (JoinedHook::BeforeFlush(_), 0) => HookId::before_flush,
            (JoinedHook::BeforeFlush(_), _) => HookId::before_flush_late,
            (JoinedHook::BeforeTurnEnd(..), 0) => HookId::before_side_turn_end_very_early,
            (JoinedHook::BeforeTurnEnd(..), 1) => HookId::before_side_turn_end_early,
            (JoinedHook::BeforeTurnEnd(..), _) => HookId::before_side_turn_end,
            (JoinedHook::AfterTurnEnd(..), 0) => HookId::after_side_turn_end,
            (JoinedHook::AfterTurnEnd(..), _) => HookId::after_side_turn_end_late,
        }
    }

    fn call(&self, cx: &mut Cx, pass: u8, l: ModelRef) -> R {
        match (self, pass) {
            (JoinedHook::BeforeFlush(player), 0) => call_hook!(cx, l, before_flush(*player)),
            (JoinedHook::BeforeFlush(player), _) => call_hook!(cx, l, before_flush_late(*player)),
            (JoinedHook::BeforeTurnEnd(side, p), 0) => call_hook!(cx, l, before_side_turn_end_very_early(*side, p)),
            (JoinedHook::BeforeTurnEnd(side, p), 1) => call_hook!(cx, l, before_side_turn_end_early(*side, p)),
            (JoinedHook::BeforeTurnEnd(side, p), _) => call_hook!(cx, l, before_side_turn_end(*side, p)),
            (JoinedHook::AfterTurnEnd(side, p), 0) => call_hook!(cx, l, after_side_turn_end(*side, p)),
            (JoinedHook::AfterTurnEnd(side, p), _) => call_hook!(cx, l, after_side_turn_end_late(*side, p)),
        }
    }
}

/// One running pass of a [`JoinedHook`]: what `Deferred::RestOfHook` needs to run the listeners
/// that follow the current one.
pub struct JoinFrame {
    hook: std::rc::Rc<JoinedHook>,
    pass: u8,
    /// The passes `pass..end` are awaited together.
    end: u8,
    ls: Listeners,
    /// The next listener of `ls` to run.
    pos: usize,
    epoch: u32,
}

/// Runs the passes `pass..end` of `hook`, which share one `Task.WhenAll`. `resume` is what is left
/// of the snapshot of `pass` when the passes are continued ahead of a listener's choice.
fn joined(cx: &mut Cx, hook: &std::rc::Rc<JoinedHook>, mut pass: u8, end: u8, mut resume: Option<(Listeners, usize, u32)>) -> R {
    while pass < end {
        let (ls, pos, epoch) = match resume.take() {
            Some(r) => r,
            None => (stage_listeners(cx.g, Scope::G, 0, hook.hook_id(pass)), 0, card_epoch(cx.g)),
        };
        if pos < ls.len() {
            let depth = cx.x.joined.len();
            cx.x.joined.push(JoinFrame { hook: hook.clone(), pass, end, ls, pos, epoch });
            let r = joined_pass(cx, hook, pass, depth);
            cx.x.joined.truncate(depth);
            if r? {
                // A listener's choice already ran everything up to the join.
                return Ok(());
            }
        }
        pass += 1;
    }
    Ok(())
}

/// The listeners of the frame at `depth`. Returns whether one of them asked for a choice, which
/// ran the rest of the frame's passes ahead of it.
fn joined_pass(cx: &mut Cx, hook: &JoinedHook, pass: u8, depth: usize) -> R<bool> {
    loop {
        let f = &mut cx.x.joined[depth];
        let Some(&l) = f.ls.get(f.pos) else { return Ok(false) };
        f.pos += 1;
        let epoch = f.epoch;
        if !still_listening_at(cx.g, l, epoch) {
            continue;
        }
        let outer = cx.x.on_pause.replace(crate::exec::Deferred::RestOfHook);
        let entered = cx.cause_enter(l);
        let r = hook.call(cx, pass, l);
        cx.cause_leave(entered);
        let ran_ahead = cx.x.on_pause.is_none();
        cx.x.on_pause = outer;
        r?;
        if ran_ahead {
            return Ok(true);
        }
    }
}

/// `Deferred::RestOfHook`: the listener that is running asked for a choice; the listeners after it
/// run first, up to the join.
pub fn rest_of_joined(cx: &mut Cx) -> R {
    let f = cx.x.joined.last_mut().expect("a joined dispatcher is running");
    let (hook, pass, end) = (f.hook.clone(), f.pass, f.end);
    let resume = (std::mem::take(&mut f.ls), f.pos, f.epoch);
    joined(cx, &hook, pass, end, Some(resume))
}

/// Query iteration: runs `$body` with `$l` bound to each listener in order.
macro_rules! each {
    ($g:ident, $scope:ident, $hook:ident, |$l:ident| $body:block) => {{
        for stage in 0..stage_count(Scope::$scope) {
            let ls = stage_listeners($g, Scope::$scope, stage, HookId::$hook);
            let epoch = card_epoch($g);
            for $l in ls {
                if still_listening_at($g, $l, epoch) $body
            }
        }
    }};
}

/// `AfterModifying*`: only listeners that are in `modifiers`, in listener order.
macro_rules! notify_modifiers {
    ($cx:ident, $scope:ident, $mods:expr, $hook:ident ( $($a:expr),* )) => {{
        if !$mods.is_empty() {
            for stage in 0..stage_count(Scope::$scope) {
                let ls = stage_listeners($cx.g, Scope::$scope, stage, HookId::$hook);
                let epoch = card_epoch($cx.g);
                for l in ls {
                    if still_listening_at($cx.g, l, epoch) && $mods.contains(&l) {
                        let entered = $cx.cause_enter(l);
                        let r = call_hook!($cx, l, $hook($($a),*));
                        $cx.cause_leave(entered);
                        r?;
                    }
                }
            }
        }
    }};
}

// ------------------------------------------------------------------ notifications

pub fn after_act_entered(cx: &mut Cx) -> R {
    notify!(cx, RN, after_act_entered());
    Ok(())
}
pub fn before_attack(cx: &mut Cx, command: &AttackCommand) -> R {
    notify!(cx, G, before_attack(command));
    Ok(())
}
pub fn after_attack(cx: &mut Cx, command: &mut AttackCommand) -> R {
    notify!(cx, G, after_attack(command));
    Ok(())
}
pub fn after_block_broken(cx: &mut Cx, creature: CreatureId) -> R {
    notify!(cx, C, after_block_broken(creature));
    Ok(())
}
pub fn after_block_cleared(cx: &mut Cx, creature: CreatureId) -> R {
    notify!(cx, G, after_block_cleared(creature));
    Ok(())
}
pub fn before_block_gained(cx: &mut Cx, creature: CreatureId, amount: Dec, props: ValueProp, card_source: Option<CardUid>) -> R {
    notify!(cx, G, before_block_gained(creature, amount, props, card_source));
    Ok(())
}
pub fn after_block_gained(cx: &mut Cx, creature: CreatureId, amount: Dec, props: ValueProp, card_source: Option<CardUid>) -> R {
    notify!(cx, G, after_block_gained(creature, amount, props, card_source));
    Ok(())
}
pub fn before_card_auto_played(cx: &mut Cx, card: CardUid, target: Option<CreatureId>, ty: AutoPlayType) -> R {
    notify!(cx, G, before_card_auto_played(card, target, ty));
    Ok(())
}
/// `Hook.AfterCardChangedPiles(runState, card.CombatState, ..)`: the combat state is the card's
/// own, which is null for a card that is not in a combat pile (a deck card, even mid-combat).
pub fn after_card_changed_piles(cx: &mut Cx, card: CardUid, old_pile: PileType, cloned_by: Option<ModelRef>) -> R {
    let combat_state = cx.card(card).pile.is_combat_pile();
    after_card_changed_piles_in(cx, combat_state, card, old_pile, cloned_by)
}
/// `Hook.AfterCardChangedPiles(runState, combatState, ..)` with `combatState` given by the
/// caller (`combat_state`: it is non-null). With a null combat state only the run-level
/// listeners (deck cards, relics, potions) are notified, whether or not a combat exists.
pub fn after_card_changed_piles_in(cx: &mut Cx, combat_state: bool, card: CardUid, old_pile: PileType, cloned_by: Option<ModelRef>) -> R {
    if combat_state {
        notify!(cx, RC, after_card_changed_piles(card, old_pile, cloned_by));
        notify!(cx, RC, after_card_changed_piles_late(card, old_pile, cloned_by));
    } else {
        notify!(cx, RN, after_card_changed_piles(card, old_pile, cloned_by));
        notify!(cx, RN, after_card_changed_piles_late(card, old_pile, cloned_by));
    }
    Ok(())
}
pub fn after_card_discarded(cx: &mut Cx, card: CardUid) -> R {
    notify!(cx, G, after_card_discarded(card));
    Ok(())
}
pub fn after_card_drawn(cx: &mut Cx, card: CardUid, from_hand_draw: bool) -> R {
    notify!(cx, G, after_card_drawn_early(card, from_hand_draw));
    notify!(cx, G, after_card_drawn(card, from_hand_draw));
    Ok(())
}
pub fn after_card_entered_combat(cx: &mut Cx, card: CardUid) -> R {
    notify!(cx, G, after_card_entered_combat(card));
    Ok(())
}
pub fn after_card_exhausted(cx: &mut Cx, card: CardUid, caused_by_ethereal: bool) -> R {
    notify!(cx, G, after_card_exhausted(card, caused_by_ethereal));
    Ok(())
}
pub fn after_card_generated_for_combat(cx: &mut Cx, card: CardUid, creator: Option<PlayerId>) -> R {
    notify!(cx, G, after_card_generated_for_combat(card, creator));
    Ok(())
}
pub fn before_card_played(cx: &mut Cx, play: &CardPlay) -> R {
    notify!(cx, G, before_card_played(play));
    Ok(())
}
pub fn after_card_played(cx: &mut Cx, play: &CardPlay) -> R {
    notify!(cx, C, after_card_played(play));
    notify!(cx, C, after_card_played_late(play));
    Ok(())
}
pub fn before_card_removed(cx: &mut Cx, card: CardUid) -> R {
    notify!(cx, RN, before_card_removed(card));
    Ok(())
}
pub fn before_combat_start(cx: &mut Cx) -> R {
    notify!(cx, RC, before_combat_start());
    notify!(cx, RC, before_combat_start_late());
    Ok(())
}
pub fn after_combat_end(cx: &mut Cx, room: &RoomInfo) -> R {
    notify!(cx, RC, after_combat_end(room));
    Ok(())
}
/// `Hook.AfterCombatVictory`. By the time this runs the player's combat state is gone, so the
/// caller decides which listeners still exist; the scope is the run-level one.
pub fn after_combat_victory(cx: &mut Cx, room: &RoomInfo) -> R {
    notify!(cx, RC, after_combat_victory_early(room));
    notify!(cx, RC, after_combat_victory(room));
    Ok(())
}
pub fn after_creature_added_to_combat(cx: &mut Cx, creature: CreatureId) -> R {
    notify!(cx, C, after_creature_added_to_combat(creature));
    Ok(())
}
pub fn after_current_hp_changed(cx: &mut Cx, creature: CreatureId, delta: Dec) -> R {
    notify!(cx, RC, after_current_hp_changed(creature, delta));
    Ok(())
}
pub fn after_damage_given(cx: &mut Cx, dealer: Option<CreatureId>, result: &DamageResult, props: ValueProp, target: CreatureId, card_source: Option<CardUid>) -> R {
    notify!(cx, C, after_damage_given(dealer, result, props, target, card_source));
    Ok(())
}
pub fn before_damage_received(cx: &mut Cx, target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    notify!(cx, RC, before_damage_received(target, amount, props, dealer, card_source));
    Ok(())
}
pub fn after_damage_received(cx: &mut Cx, target: CreatureId, result: &DamageResult, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    notify!(cx, RC, after_damage_received(target, result, props, dealer, card_source));
    notify!(cx, RC, after_damage_received_late(target, result, props, dealer, card_source));
    Ok(())
}
pub fn before_death(cx: &mut Cx, creature: CreatureId) -> R {
    notify!(cx, RC, before_death(creature));
    Ok(())
}
pub fn after_death(cx: &mut Cx, creature: CreatureId, was_removal_prevented: bool) -> R {
    notify_parkable!(cx, RC, after_death(creature, was_removal_prevented));
    Ok(())
}
pub fn after_gold_gained(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, RN, after_gold_gained(player));
    Ok(())
}
pub fn after_died_to_doom(cx: &mut Cx, creatures: &[CreatureId]) -> R {
    notify_parkable!(cx, C, after_died_to_doom(creatures));
    Ok(())
}
pub fn after_energy_reset(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_energy_reset(player));
    notify!(cx, G, after_energy_reset_late(player));
    Ok(())
}
pub fn after_energy_spent(cx: &mut Cx, card: CardUid, amount: i32) -> R {
    notify!(cx, G, after_energy_spent(card, amount));
    Ok(())
}
pub fn before_flush(cx: &mut Cx, player: PlayerId) -> R {
    joined(cx, &std::rc::Rc::new(JoinedHook::BeforeFlush(player)), 0, 2, None)
}
pub fn after_flush(cx: &mut Cx, player: PlayerId, flushed: &[CardUid], retained: &[CardUid]) -> R {
    notify!(cx, G, after_flush(player, flushed, retained));
    Ok(())
}
pub fn after_forge(cx: &mut Cx, player: PlayerId, amount: Dec, source: Option<ModelRef>) -> R {
    notify!(cx, G, after_forge(player, amount, source));
    Ok(())
}
pub fn before_hand_draw(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, before_hand_draw(player));
    notify!(cx, G, before_hand_draw_late(player));
    Ok(())
}
pub fn after_hand_emptied(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_hand_emptied(player));
    Ok(())
}
pub fn after_modifying_block_amount(cx: &mut Cx, modified: Dec, card_source: Option<CardUid>, play: Option<&CardPlay>, mods: &Modifiers) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_block_amount(modified, card_source, play));
    Ok(())
}
pub fn after_modifying_card_play_count(cx: &mut Cx, card: CardUid, mods: &Modifiers) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_card_play_count(card));
    Ok(())
}
pub fn after_modifying_card_reward_options(cx: &mut Cx, mods: &Modifiers) -> R {
    notify_modifiers!(cx, RN, mods, after_modifying_card_reward_options());
    Ok(())
}
pub fn after_modifying_damage_amount(cx: &mut Cx, card_source: Option<CardUid>, mods: &Modifiers) -> R {
    notify_modifiers!(cx, RC, mods, after_modifying_damage_amount(card_source));
    Ok(())
}
pub fn after_modifying_energy_gain(cx: &mut Cx, mods: &Modifiers) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_energy_gain());
    Ok(())
}
pub fn after_modifying_gold_gained(cx: &mut Cx, player: PlayerId, mods: &Modifiers, amount: Dec) -> R {
    notify_modifiers!(cx, RC, mods, after_modifying_gold_gained(player, amount));
    Ok(())
}
pub fn after_modifying_hand_draw(cx: &mut Cx, mods: &Modifiers) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_hand_draw());
    Ok(())
}
pub fn after_modifying_hp_lost_before_osty(cx: &mut Cx, mods: &Modifiers) -> R {
    notify_modifiers!(cx, RC, mods, after_modifying_hp_lost_before_osty());
    Ok(())
}
pub fn after_modifying_hp_lost_after_osty(cx: &mut Cx, mods: &Modifiers) -> R {
    notify_modifiers!(cx, RC, mods, after_modifying_hp_lost_after_osty());
    Ok(())
}
pub fn after_modifying_orb_passive_trigger_count(cx: &mut Cx, orb: OrbRef, mods: &Modifiers) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_orb_passive_trigger_count(orb));
    Ok(())
}
pub fn after_modifying_power_amount_given(cx: &mut Cx, mods: &Modifiers, power: PowerRef) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_power_amount_given(power));
    Ok(())
}
pub fn after_modifying_power_amount_received(cx: &mut Cx, mods: &Modifiers, power: PowerRef) -> R {
    notify_modifiers!(cx, G, mods, after_modifying_power_amount_received(power));
    Ok(())
}
pub fn after_modifying_rewards(cx: &mut Cx, mods: &Modifiers) -> R {
    notify_modifiers!(cx, RN, mods, after_modifying_rewards());
    Ok(())
}
pub fn after_orb_channeled(cx: &mut Cx, player: PlayerId, orb: OrbRef) -> R {
    notify!(cx, G, after_orb_channeled(player, orb));
    Ok(())
}
pub fn after_orb_evoked(cx: &mut Cx, orb: &OrbInst, targets: &[CreatureId]) -> R {
    notify!(cx, G, after_orb_evoked(orb, targets));
    Ok(())
}
pub fn after_osty_revived(cx: &mut Cx, osty: CreatureId) -> R {
    notify!(cx, G, after_osty_revived(osty));
    Ok(())
}
pub fn after_player_turn_start(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_player_turn_start_early(player));
    notify!(cx, G, after_player_turn_start(player));
    notify!(cx, G, after_player_turn_start_late(player));
    Ok(())
}
pub fn after_auto_post_play_phase_entered(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_auto_post_play_phase_entered(player));
    Ok(())
}
pub fn after_auto_pre_play_phase_entered(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_auto_pre_play_phase_entered_early(player));
    notify!(cx, G, after_auto_pre_play_phase_entered(player));
    notify!(cx, G, after_auto_pre_play_phase_entered_late(player));
    Ok(())
}
pub fn after_potion_discarded(cx: &mut Cx, potion: PotionRef, id: PotionId) -> R {
    notify!(cx, RC, after_potion_discarded(potion, id));
    Ok(())
}
pub fn after_potion_procured(cx: &mut Cx, potion: PotionRef) -> R {
    notify!(cx, RC, after_potion_procured(potion));
    Ok(())
}
pub fn before_potion_used(cx: &mut Cx, potion: PotionRef, id: PotionId, target: Option<CreatureId>) -> R {
    notify!(cx, RC, before_potion_used(potion, id, target));
    Ok(())
}
pub fn after_potion_used(cx: &mut Cx, potion: PotionRef, id: PotionId, target: Option<CreatureId>) -> R {
    notify!(cx, RC, after_potion_used(potion, id, target));
    Ok(())
}
pub fn before_power_amount_changed(cx: &mut Cx, power: PowerRef, amount: Dec, target: CreatureId, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    notify!(cx, G, before_power_amount_changed(power, amount, target, applier, card_source));
    Ok(())
}
pub fn after_power_amount_changed(cx: &mut Cx, power: PowerRef, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    notify!(cx, G, after_power_amount_changed(power, amount, applier, card_source));
    Ok(())
}
fn in_stage_listeners(g: &Game, scope: Scope, hook: HookId, who: ModelRef) -> bool {
    (0..stage_count(scope)).any(|s| stage_listeners(g, scope, s, hook).contains(&who)) && still_listening(g, who)
}
pub fn after_preventing_block_clear(cx: &mut Cx, preventer: ModelRef, creature: CreatureId) -> R {
    if in_stage_listeners(cx.g, Scope::G, HookId::after_preventing_block_clear, preventer) {
        call_attributed!(cx, preventer, after_preventing_block_clear(creature))?;
    }
    Ok(())
}
pub fn after_preventing_death(cx: &mut Cx, preventer: ModelRef, creature: CreatureId) -> R {
    if in_stage_listeners(cx.g, Scope::RC, HookId::after_preventing_death, preventer) {
        call_attributed!(cx, preventer, after_preventing_death(creature))?;
    }
    Ok(())
}
pub fn after_preventing_draw(cx: &mut Cx, modifier: ModelRef) -> R {
    if in_stage_listeners(cx.g, Scope::G, HookId::after_preventing_draw, modifier) {
        call_attributed!(cx, modifier, after_preventing_draw())?;
    }
    Ok(())
}
pub fn after_rest_site_heal(cx: &mut Cx, player: PlayerId, is_mimicked: bool) -> R {
    notify!(cx, RN, after_rest_site_heal(player, is_mimicked));
    Ok(())
}
pub fn after_rest_site_smith(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, RN, after_rest_site_smith(player));
    Ok(())
}
pub fn before_room_entered(cx: &mut Cx, room: &RoomInfo) -> R {
    notify!(cx, RN, before_room_entered(room));
    Ok(())
}
pub fn after_room_entered(cx: &mut Cx, room: &RoomInfo) -> R {
    notify!(cx, RN, after_room_entered(room));
    Ok(())
}
pub fn after_shuffle(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_shuffle(player));
    Ok(())
}
pub fn before_side_turn_start(cx: &mut Cx, side: CombatSide, participants: &[CreatureId]) -> R {
    notify_parkable!(cx, G, before_side_turn_start(side, participants));
    Ok(())
}
pub fn after_side_turn_start(cx: &mut Cx, side: CombatSide, participants: &[CreatureId]) -> R {
    notify!(cx, G, after_side_turn_start(side, participants));
    notify!(cx, G, after_side_turn_start_late(side, participants));
    Ok(())
}
pub fn after_stars_gained(cx: &mut Cx, player: PlayerId, amount: i32) -> R {
    notify!(cx, G, after_stars_gained(player, amount));
    Ok(())
}
pub fn after_stars_spent(cx: &mut Cx, player: PlayerId, amount: i32) -> R {
    notify!(cx, G, after_stars_spent(player, amount));
    Ok(())
}
pub fn after_summon(cx: &mut Cx, amount: Dec) -> R {
    notify!(cx, G, after_summon(amount));
    Ok(())
}
pub fn after_taking_extra_turn(cx: &mut Cx, player: PlayerId) -> R {
    notify!(cx, G, after_taking_extra_turn(player));
    Ok(())
}
/// `Hook.BeforeTurnEnd`
pub fn before_turn_end(cx: &mut Cx, side: CombatSide, participants: &[CreatureId]) -> R {
    joined(cx, &std::rc::Rc::new(JoinedHook::BeforeTurnEnd(side, participants.to_vec())), 0, 3, None)
}
/// `Hook.AfterTurnEnd`: each pass has its own `Task.WhenAll`.
pub fn after_turn_end(cx: &mut Cx, side: CombatSide, participants: &[CreatureId]) -> R {
    let hook = std::rc::Rc::new(JoinedHook::AfterTurnEnd(side, participants.to_vec()));
    joined(cx, &hook, 0, 1, None)?;
    joined(cx, &hook, 1, 2, None)
}
pub fn modify_shuffle_order(cx: &mut Cx, player: PlayerId, is_initial_shuffle: bool) -> R {
    notify!(cx, G, modify_shuffle_order(player, is_initial_shuffle));
    Ok(())
}

// ------------------------------------------------------------------ queries

pub fn modify_attack_hit_count(g: &Game, attack: &AttackCommand, original: i32) -> i32 {
    let mut n = original;
    each!(g, G, modify_attack_hit_count, |l| {
        n = call_hook!(g, l, modify_attack_hit_count(attack, n));
    });
    n
}

pub fn modify_block(g: &Game, target: CreatureId, block: Dec, props: ValueProp, card_source: Option<CardUid>, play: Option<&CardPlay>) -> (Dec, Modifiers) {
    let mut mods = Modifiers::new();
    let mut num = block;
    if let Some(c) = card_source {
        if let Some(e) = &g.card(c).enchant {
            let b = enchantment_b(e.id);
            num += b.enchant_block_additive(g, c, num);
            num *= b.enchant_block_multiplicative(g, c, num);
        }
    }
    each!(g, G, modify_block_additive, |l| {
        let d = call_hook!(g, l, modify_block_additive(target, num, props, card_source, play));
        num += d;
        if d != Dec::ZERO {
            mods.push(l);
        }
    });
    each!(g, G, modify_block_multiplicative, |l| {
        let d = call_hook!(g, l, modify_block_multiplicative(target, num, props, card_source, play));
        num *= d;
        if d != Dec::ONE {
            mods.push(l);
        }
    });
    (num.max(Dec::ZERO), mods)
}

pub fn modify_card_play_count(g: &Game, card: CardUid, play_count: i32, target: Option<CreatureId>) -> (i32, Modifiers) {
    let mut mods = Modifiers::new();
    let mut n = play_count;
    each!(g, G, modify_card_play_count, |l| {
        let before = n;
        n = call_hook!(g, l, modify_card_play_count(card, target, n));
        if n != before {
            mods.push(l);
        }
    });
    (n, mods)
}

pub fn modify_card_play_result_pile_type_and_position(
    g: &Game, card: CardUid, is_auto_play: bool, resources: &ResourceInfo, pile: PileType, position: CardPilePosition,
) -> (PileType, CardPilePosition, Modifiers) {
    let mut mods = Modifiers::new();
    let (mut p, mut pos) = (pile, position);
    each!(g, G, modify_card_play_result_pile_type_and_position, |l| {
        let (bp, bpos) = (p, pos);
        (p, pos) = call_hook!(g, l, modify_card_play_result_pile_type_and_position(card, is_auto_play, resources, p, pos));
        if bp != p || bpos != pos {
            mods.push(l);
        }
    });
    (p, pos, mods)
}

bitflags::bitflags! {
    /// `ModifyDamageHookType`
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct DamageHooks: u8 {
        const ADDITIVE = 2;
        const MULTIPLICATIVE = 4;
        const CAP = 8;
        const ALL = 14;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardPreviewMode {
    None,
    Normal,
    Upgrade,
    MultiCreatureTargeting,
}

fn modify_damage_internal(
    g: &Game, target: Option<CreatureId>, dealer: Option<CreatureId>, damage: Dec, props: ValueProp, card_source: Option<CardUid>, which: DamageHooks,
) -> (Dec, Modifiers) {
    let mut num = damage;
    let mut mods = Modifiers::new();
    if which.contains(DamageHooks::ADDITIVE) {
        each!(g, RC, modify_damage_additive, |l| {
            let d = call_hook!(g, l, modify_damage_additive(target, num, props, dealer, card_source));
            num += d;
            if d != Dec::ZERO {
                mods.push(l);
            }
        });
    }
    if which.contains(DamageHooks::MULTIPLICATIVE) {
        each!(g, RC, modify_damage_multiplicative, |l| {
            let d = call_hook!(g, l, modify_damage_multiplicative(target, num, props, dealer, card_source));
            num *= d;
            if d != Dec::ONE {
                mods.push(l);
            }
        });
    }
    if which.contains(DamageHooks::CAP) {
        let mut cap: Option<Dec> = None;
        each!(g, RC, modify_damage_cap, |l| {
            if let Some(c) = call_hook!(g, l, modify_damage_cap(target, props, dealer, card_source)) {
                if cap.is_none_or(|cur| c < cur) {
                    cap = Some(c);
                    if num > c {
                        num = c;
                        mods.push(l);
                    }
                }
            }
        });
    }
    (num, mods)
}

/// `Hook.ModifyDamage`
pub fn modify_damage(
    g: &Game, target: Option<CreatureId>, dealer: Option<CreatureId>, damage: Dec, props: ValueProp, card_source: Option<CardUid>, which: DamageHooks,
    preview: CardPreviewMode,
) -> (Dec, Modifiers) {
    let mut num = damage;
    if let Some(c) = card_source {
        if let Some(e) = &g.card(c).enchant {
            let b = enchantment_b(e.id);
            if which.contains(DamageHooks::ADDITIVE) {
                num += b.enchant_damage_additive(g, c, num, props);
            }
            if which.contains(DamageHooks::MULTIPLICATIVE) {
                num *= b.enchant_damage_multiplicative(g, c, num, props);
            }
        }
    }
    let mut multi = target.is_none() && preview == CardPreviewMode::MultiCreatureTargeting;
    if multi {
        multi = match card_source {
            Some(c) => {
                let tt = card_b(g.card(c).id).target_type(g, c);
                matches!(tt, TargetType::AllEnemies | TargetType::RandomEnemy) && matches!(g.card(c).pile, PileType::Hand | PileType::Play)
            }
            None => false,
        };
    }
    if multi {
        let mut all_same = true;
        let mut first: Option<Dec> = None;
        let mut mods = Modifiers::new();
        for e in g.hittable_enemies() {
            let (v, m) = modify_damage_internal(g, Some(e), dealer, num, props, card_source, which);
            match first {
                None => first = Some(v),
                Some(f) => {
                    if v.trunc_i32() != f.trunc_i32() {
                        all_same = false;
                        break;
                    }
                }
            }
            for x in m {
                if !mods.contains(&x) {
                    mods.push(x);
                }
            }
        }
        if let (Some(f), true) = (first, all_same) {
            return (f.max(Dec::ZERO), mods);
        }
    }
    let (v, mods) = modify_damage_internal(g, target, dealer, num, props, card_source, which);
    (v.max(Dec::ZERO), mods)
}

pub fn modify_energy_cost_in_combat(g: &Game, card: CardUid, original: Dec) -> Dec {
    if original < Dec::ZERO {
        return original;
    }
    let mut cost = original;
    each!(g, G, try_modify_energy_cost_in_combat, |l| {
        if let Some(c) = call_hook!(g, l, try_modify_energy_cost_in_combat(card, cost)) {
            cost = c;
        }
    });
    each!(g, G, try_modify_energy_cost_in_combat_late, |l| {
        if let Some(c) = call_hook!(g, l, try_modify_energy_cost_in_combat_late(card, cost)) {
            cost = c;
        }
    });
    cost
}

pub fn modify_keywords_in_combat(g: &Game, card: CardUid, keywords: Keywords) -> Keywords {
    let mut k = keywords;
    each!(g, C, try_modify_keywords_in_combat, |l| {
        k = call_hook!(g, l, try_modify_keywords_in_combat(card, k));
    });
    k
}

pub fn modify_energy_gain(g: &Game, player: PlayerId, original: Dec) -> (Dec, Modifiers) {
    let mut num = original;
    let mut mods = Modifiers::new();
    each!(g, G, modify_energy_gain, |l| {
        let before = num;
        num = call_hook!(g, l, modify_energy_gain(player, num));
        if before.trunc_i32() != num.trunc_i32() {
            mods.push(l);
        }
    });
    (num, mods)
}

pub fn modify_gold_gained(g: &Game, player: PlayerId, amount: Dec) -> (Dec, Modifiers) {
    let mut num = amount;
    let mut mods = Modifiers::new();
    each!(g, RC, modify_gold_gained, |l| {
        let before = num;
        num = call_hook!(g, l, modify_gold_gained(player, num));
        if before.trunc_i32() != num.trunc_i32() {
            mods.push(l);
        }
    });
    (num, mods)
}

pub fn modify_hand_draw(g: &Game, player: PlayerId, original: Dec) -> (Dec, Modifiers) {
    let mut num = original;
    let mut mods = Modifiers::new();
    each!(g, G, modify_hand_draw, |l| {
        let before = num;
        num = call_hook!(g, l, modify_hand_draw(player, num));
        if before.trunc_i32() != num.trunc_i32() {
            mods.push(l);
        }
    });
    each!(g, G, modify_hand_draw_late, |l| {
        let before = num;
        num = call_hook!(g, l, modify_hand_draw_late(player, num));
        if before.trunc_i32() != num.trunc_i32() {
            mods.push(l);
        }
    });
    (num, mods)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HpLossPhase {
    BeforeOsty,
    AfterOsty,
}

pub fn modify_hp_lost(
    g: &Game, target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>, phase: HpLossPhase,
) -> (Dec, Modifiers) {
    let mut num = amount;
    let mut mods = Modifiers::new();
    macro_rules! pass {
        ($hook:ident) => {
            each!(g, RC, $hook, |l| {
                let before = num;
                num = call_hook!(g, l, $hook(target, num, props, dealer, card_source));
                if before.trunc_i32() != num.trunc_i32() {
                    mods.push(l);
                }
            });
        };
    }
    match phase {
        HpLossPhase::BeforeOsty => {
            pass!(modify_hp_lost_before_osty);
            pass!(modify_hp_lost_before_osty_late);
        }
        HpLossPhase::AfterOsty => {
            pass!(modify_hp_lost_after_osty);
            pass!(modify_hp_lost_after_osty_late);
        }
    }
    (num, mods)
}

pub fn modify_max_energy(g: &Game, player: PlayerId, amount: Dec) -> Dec {
    modify_max_energy_mods(g, player, amount).0
}

/// [`modify_max_energy`] with the models that changed it (for the log).
pub fn modify_max_energy_mods(g: &Game, player: PlayerId, amount: Dec) -> (Dec, Modifiers) {
    let mut num = amount;
    let mut mods = Modifiers::new();
    each!(g, G, modify_max_energy, |l| {
        let before = num;
        num = call_hook!(g, l, modify_max_energy(player, num));
        if before.trunc_i32() != num.trunc_i32() {
            mods.push(l);
        }
    });
    (num, mods)
}

pub fn modify_odds_increase_for_unrolled_room_type(g: &Game, room_type: RoomType, odds_increase: f32) -> f32 {
    let mut v = odds_increase;
    each!(g, RN, modify_odds_increase_for_unrolled_room_type, |l| {
        v = call_hook!(g, l, modify_odds_increase_for_unrolled_room_type(room_type, v));
    });
    v
}

pub fn modify_orb_passive_trigger_count(g: &Game, orb: OrbRef, trigger_count: i32) -> (i32, Modifiers) {
    let mut mods = Modifiers::new();
    let mut n = trigger_count;
    each!(g, G, modify_orb_passive_trigger_counts, |l| {
        let before = n;
        n = call_hook!(g, l, modify_orb_passive_trigger_counts(orb, n));
        if n != before {
            mods.push(l);
        }
    });
    (n, mods)
}

pub fn modify_orb_value(g: &Game, orb: &OrbInst, amount: Dec) -> Dec {
    let mut num = amount;
    each!(g, G, modify_orb_value, |l| {
        num = call_hook!(g, l, modify_orb_value(orb, num));
    });
    num
}

pub fn modify_power_amount_given(g: &Game, power: PowerId, giver: CreatureId, amount: Dec, target: Option<CreatureId>, card_source: Option<CardUid>) -> (Dec, Modifiers) {
    let mut num = amount;
    let mut mods = Modifiers::new();
    each!(g, G, modify_power_amount_given_additive, |l| {
        let d = call_hook!(g, l, modify_power_amount_given_additive(power, giver, num, target, card_source));
        num += d;
        if d != Dec::ZERO {
            mods.push(l);
        }
    });
    each!(g, G, modify_power_amount_given_multiplicative, |l| {
        let d = call_hook!(g, l, modify_power_amount_given_multiplicative(power, giver, num, target, card_source));
        num *= d;
        if d != Dec::ONE {
            mods.push(l);
        }
    });
    (num, mods)
}

pub fn modify_power_amount_received(g: &Game, power: PowerId, target: CreatureId, amount: Dec, giver: Option<CreatureId>) -> (Dec, Modifiers) {
    let mut num = amount;
    let mut mods = Modifiers::new();
    each!(g, G, try_modify_power_amount_received, |l| {
        if let Some(v) = call_hook!(g, l, try_modify_power_amount_received(power, target, num, giver)) {
            num = v;
            mods.push(l);
        }
    });
    (num, mods)
}

pub fn modify_rest_site_heal_amount(g: &Game, creature: CreatureId, amount: Dec) -> Dec {
    let mut num = amount;
    each!(g, RN, modify_rest_site_heal_amount, |l| {
        num = call_hook!(g, l, modify_rest_site_heal_amount(creature, num));
    });
    num
}

pub fn modify_star_cost(g: &Game, card: CardUid, original: Dec) -> Dec {
    if original < Dec::ZERO {
        return original;
    }
    let mut cost = original;
    each!(g, G, try_modify_star_cost, |l| {
        if let Some(c) = call_hook!(g, l, try_modify_star_cost(card, cost)) {
            cost = c;
        }
    });
    cost
}

pub fn modify_summon_amount(g: &Game, amount: Dec, source: Option<ModelRef>) -> Dec {
    let mut num = amount;
    each!(g, G, modify_summon_amount, |l| {
        num = call_hook!(g, l, modify_summon_amount(num, source));
    });
    num
}

pub fn modify_unblocked_damage_target(g: &Game, original: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>) -> CreatureId {
    let mut t = original;
    each!(g, C, modify_unblocked_damage_target, |l| {
        t = call_hook!(g, l, modify_unblocked_damage_target(t, amount, props, dealer));
    });
    t
}

pub fn modify_x_value(g: &Game, card: CardUid, original: i32) -> i32 {
    let mut n = original;
    each!(g, G, modify_x_value, |l| {
        n = call_hook!(g, l, modify_x_value(card, n));
    });
    n
}

/// First listener returning `false` wins; returns it as the preventer.
macro_rules! should_all {
    ($g:ident, $scope:ident, $hook:ident ( $($a:expr),* )) => {{
        let mut preventer: Option<ModelRef> = None;
        'outer: for stage in 0..stage_count(Scope::$scope) {
            let ls = stage_listeners($g, Scope::$scope, stage, HookId::$hook);
            let epoch = card_epoch($g);
            for l in ls {
                if still_listening_at($g, l, epoch) && !call_hook!($g, l, $hook($($a),*)) {
                    preventer = Some(l);
                    break 'outer;
                }
            }
        }
        preventer
    }};
}

/// True if any listener returns `true`.
macro_rules! should_any {
    ($g:ident, $scope:ident, $hook:ident ( $($a:expr),* )) => {{
        let mut found = false;
        'outer: for stage in 0..stage_count(Scope::$scope) {
            let ls = stage_listeners($g, Scope::$scope, stage, HookId::$hook);
            let epoch = card_epoch($g);
            for l in ls {
                if still_listening_at($g, l, epoch) && call_hook!($g, l, $hook($($a),*)) {
                    found = true;
                    break 'outer;
                }
            }
        }
        found
    }};
}

pub fn should_add_to_deck(g: &Game, card: CardUid) -> Result<(), ModelRef> {
    match should_all!(g, RN, should_add_to_deck(card)) {
        Some(p) => Err(p),
        None => Ok(()),
    }
}
pub fn should_afflict(g: &Game, card: CardUid, affliction: AfflictionId) -> bool {
    should_all!(g, G, should_afflict(card, affliction)).is_none()
}
pub fn should_allow_hitting(g: &Game, creature: CreatureId) -> bool {
    should_all!(g, G, should_allow_hitting(creature)).is_none()
}
pub fn should_allow_merchant_card_removal(g: &Game) -> bool {
    should_all!(g, RN, should_allow_merchant_card_removal()).is_none()
}
pub fn should_allow_targeting(g: &Game, target: CreatureId) -> Result<(), ModelRef> {
    match should_all!(g, G, should_allow_targeting(target)) {
        Some(p) => Err(p),
        None => Ok(()),
    }
}
pub fn should_clear_block(g: &Game, creature: CreatureId) -> Result<(), ModelRef> {
    match should_all!(g, G, should_clear_block(creature)) {
        Some(p) => Err(p),
        None => Ok(()),
    }
}
pub fn should_creature_be_removed_from_combat_after_death(g: &Game, creature: CreatureId) -> bool {
    should_all!(g, C, should_creature_be_removed_from_combat_after_death(creature)).is_none()
}
pub fn should_die(g: &Game, creature: CreatureId) -> Result<(), ModelRef> {
    if let Some(p) = should_all!(g, RC, should_die(creature)) {
        return Err(p);
    }
    if let Some(p) = should_all!(g, RC, should_die_late(creature)) {
        return Err(p);
    }
    Ok(())
}
pub fn should_disable_remaining_rest_site_options(g: &Game, player: PlayerId) -> bool {
    should_all!(g, RN, should_disable_remaining_rest_site_options(player)).is_none()
}
pub fn should_draw(g: &Game, player: PlayerId, from_hand_draw: bool) -> Result<(), ModelRef> {
    match should_all!(g, G, should_draw(player, from_hand_draw)) {
        Some(p) => Err(p),
        None => Ok(()),
    }
}
pub fn should_ethereal_trigger(g: &Game, card: CardUid) -> bool {
    should_all!(g, G, should_ethereal_trigger(card)).is_none()
}
pub fn should_flush(g: &Game, player: PlayerId) -> bool {
    should_all!(g, G, should_flush(player)).is_none()
}
pub fn should_generate_treasure(g: &Game, player: PlayerId) -> bool {
    should_all!(g, RN, should_generate_treasure(player)).is_none()
}
pub fn should_gain_stars(g: &Game, amount: Dec) -> bool {
    should_all!(g, G, should_gain_stars(amount)).is_none()
}
pub fn should_pay_excess_energy_cost_with_stars(g: &Game) -> bool {
    should_any!(g, G, should_pay_excess_energy_cost_with_stars())
}
pub fn should_play(g: &Game, card: CardUid, auto_play_type: AutoPlayType) -> Result<(), ModelRef> {
    match should_all!(g, G, should_play(card, auto_play_type)) {
        Some(p) => Err(p),
        None => Ok(()),
    }
}
pub fn should_player_reset_energy(g: &Game, player: PlayerId) -> bool {
    should_all!(g, G, should_player_reset_energy(player)).is_none()
}
pub fn should_proceed_to_next_map_point(g: &Game) -> bool {
    should_all!(g, RN, should_proceed_to_next_map_point()).is_none()
}
pub fn should_procure_potion(g: &Game, player: PlayerId, potion: PotionId) -> bool {
    should_all!(g, RC, should_procure_potion(player, potion)).is_none()
}
pub fn should_stop_combat_from_ending(g: &Game) -> bool {
    should_any!(g, C, should_stop_combat_from_ending())
}
pub fn should_take_extra_turn(g: &Game, player: PlayerId) -> bool {
    should_any!(g, G, should_take_extra_turn(player))
}
pub fn should_force_potion_reward(g: &Game, player: PlayerId, room_type: RoomType) -> bool {
    // C# evaluates every listener (`flag = flag || ...` still short-circuits the call once true).
    should_any!(g, RN, should_force_potion_reward(player, room_type))
}
pub fn should_allow_free_travel(g: &Game) -> bool {
    should_any!(g, RN, should_allow_free_travel())
}
pub fn should_power_be_removed_on_death(g: &Game, power: PowerRef) -> bool {
    if !g.creature(power.owner).in_combat {
        return true;
    }
    should_all!(g, C, should_power_be_removed_on_death(power)).is_none()
}

// ------------------------------------------------------------------ run-level dispatchers

use crate::run::rest::RestOption;
use crate::run::shop::ShopEntryInfo;
use crate::run::types::{CardCreationOptions, CardReward, CardRewardAlt, Reward};

pub fn after_reward_taken(cx: &mut Cx, reward: &Reward) -> R {
    notify!(cx, RN, after_reward_taken(reward));
    Ok(())
}

/// Collects the listeners that reported a modification (`modified` set to true).
macro_rules! notify_collect {
    ($cx:ident, $scope:ident, $mods:ident, $hook:ident ( $($a:expr),* )) => {{
        for stage in 0..stage_count(Scope::$scope) {
            let ls = stage_listeners($cx.g, Scope::$scope, stage, HookId::$hook);
            let epoch = card_epoch($cx.g);
            for l in ls {
                if still_listening_at($cx.g, l, epoch) {
                    let mut modified = false;
                    call_hook!($cx, l, $hook($($a,)* &mut modified))?;
                    if modified {
                        $mods.push(l);
                    }
                }
            }
        }
    }};
}

/// `Hook.ModifyRewards`
pub fn modify_rewards(cx: &mut Cx, player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>) -> R<Modifiers> {
    let mut mods = Modifiers::new();
    notify_collect!(cx, RN, mods, try_modify_rewards(player, rewards, room));
    notify_collect!(cx, RN, mods, try_modify_rewards_late(player, rewards, room));
    Ok(mods)
}

/// `Hook.ModifyCardRewardCreationOptions`
pub fn modify_card_reward_creation_options(cx: &mut Cx, player: PlayerId, options: &mut CardCreationOptions) -> R {
    notify!(cx, RN, modify_card_reward_creation_options(player, options));
    notify!(cx, RN, modify_card_reward_creation_options_late(player, options));
    Ok(())
}

/// `Hook.TryModifyCardRewardOptions`
pub fn try_modify_card_reward_options(cx: &mut Cx, player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions) -> R<Modifiers> {
    let mut mods = Modifiers::new();
    notify_collect!(cx, RN, mods, try_modify_card_reward_options(player, cards, options));
    notify_collect!(cx, RN, mods, try_modify_card_reward_options_late(player, cards, options));
    Ok(mods)
}

/// `Hook.ModifyCardRewardAlternatives`
pub fn modify_card_reward_alternatives(cx: &mut Cx, player: PlayerId, reward: &CardReward, alternatives: &mut Vec<CardRewardAlt>) -> R<Modifiers> {
    let mut mods = Modifiers::new();
    notify_collect!(cx, RN, mods, try_modify_card_reward_alternatives(player, reward, alternatives));
    Ok(mods)
}

/// `Hook.ModifyCardBeingAddedToDeck`: returns the card that should actually enter the deck.
pub fn modify_card_being_added_to_deck(cx: &mut Cx, card: CardUid) -> R<CardUid> {
    let mut card = card;
    for late in [false, true] {
        let hook_id = if late { HookId::try_modify_card_being_added_to_deck_late } else { HookId::try_modify_card_being_added_to_deck };
        let ls = stage_listeners(cx.g, Scope::RN, 0, hook_id);
        let epoch = card_epoch(cx.g);
        for l in ls {
            if still_listening_at(cx.g, l, epoch) {
                let mut replacement = None;
                if late {
                    call_hook!(cx, l, try_modify_card_being_added_to_deck_late(card, &mut replacement))?;
                } else {
                    call_hook!(cx, l, try_modify_card_being_added_to_deck(card, &mut replacement))?;
                }
                if let Some(r) = replacement {
                    card = r;
                }
            }
        }
    }
    Ok(card)
}

pub fn after_add_to_deck_prevented(cx: &mut Cx, preventer: ModelRef, card: CardUid) -> R {
    if still_listening(cx.g, preventer) {
        call_hook!(cx, preventer, after_add_to_deck_prevented(card))?;
    }
    Ok(())
}

pub fn modify_card_reward_upgrade_odds(g: &Game, card: CardUid, odds: Dec) -> Dec {
    let mut num = odds;
    each!(g, RN, modify_card_reward_upgrade_odds, |l| {
        num = call_hook!(g, l, modify_card_reward_upgrade_odds(card, num));
    });
    num
}

pub fn should_allow_selecting_more_card_rewards(g: &Game) -> bool {
    should_any!(g, RN, should_allow_selecting_more_card_rewards())
}

pub fn modify_merchant_card_pool(cx: &mut Cx, player: PlayerId, options: &mut Vec<CardId>) -> R {
    notify!(cx, RN, modify_merchant_card_pool(player, options));
    Ok(())
}

pub fn modify_merchant_card_rarity(g: &Game, rarity: CardRarity) -> CardRarity {
    let mut r = rarity;
    each!(g, RN, modify_merchant_card_rarity, |l| {
        r = call_hook!(g, l, modify_merchant_card_rarity(r));
    });
    r
}

pub fn modify_merchant_card_creation_results(cx: &mut Cx, player: PlayerId, cards: &mut Vec<CardUid>) -> R {
    notify!(cx, RN, modify_merchant_card_creation_results(player, cards));
    Ok(())
}

pub fn modify_merchant_price(g: &Game, player: PlayerId, entry: &ShopEntryInfo, cost: Dec) -> Dec {
    let mut num = cost;
    each!(g, RN, modify_merchant_price, |l| {
        num = call_hook!(g, l, modify_merchant_price(player, entry, num));
    });
    num
}

pub fn should_refill_merchant_entry(g: &Game, player: PlayerId, entry: &ShopEntryInfo) -> bool {
    should_any!(g, RN, should_refill_merchant_entry(player, entry))
}

pub fn after_item_purchased(cx: &mut Cx, player: PlayerId, entry: &ShopEntryInfo, gold_spent: i32) -> R {
    notify!(cx, RN, after_item_purchased(player, entry, gold_spent));
    Ok(())
}

pub fn modify_rest_site_options(cx: &mut Cx, player: PlayerId, options: &mut Vec<RestOption>) -> R<Modifiers> {
    let mut mods = Modifiers::new();
    notify_collect!(cx, RN, mods, try_modify_rest_site_options(player, options));
    Ok(mods)
}

pub fn modify_rest_site_heal_rewards(cx: &mut Cx, player: PlayerId, rewards: &mut Vec<Reward>, is_mimicked: bool) -> R<Modifiers> {
    let mut mods = Modifiers::new();
    notify_collect!(cx, RN, mods, try_modify_rest_site_heal_rewards(player, rewards, is_mimicked));
    Ok(mods)
}

/// `Hook.ModifyGeneratedMap` (+ Late) then `AfterMapGenerated`; listeners edit `g.run.map` in place.
pub fn modify_generated_map(cx: &mut Cx, act_index: i32) -> R {
    notify!(cx, RN, modify_generated_map(act_index));
    notify!(cx, RN, modify_generated_map_late(act_index));
    notify!(cx, RN, after_map_generated(act_index));
    Ok(())
}

pub fn modify_next_event(g: &Game, event: EventId) -> EventId {
    let mut e = event;
    each!(g, RN, modify_next_event, |l| {
        e = call_hook!(g, l, modify_next_event(e));
    });
    e
}

pub fn modify_unknown_map_point_room_types(g: &Game, types: Vec<RoomType>) -> Vec<RoomType> {
    let mut t = types;
    each!(g, RN, modify_unknown_map_point_room_types, |l| {
        t = call_hook!(g, l, modify_unknown_map_point_room_types(t.clone()));
    });
    t
}

pub fn should_allow_ancient(g: &Game, ancient: EventId) -> bool {
    should_all!(g, RN, should_allow_ancient(ancient)).is_none()
}

/// `CardReward.OnRelicObtained(relic)`: the new relic alone gets to modify a card reward that is
/// already on offer (`TryModifyCardRewardOptions`, then `...Late`, each followed by its
/// `AfterModifyingRewards` when it reports a change).
pub fn relic_modify_offered_card_reward(cx: &mut Cx, player: PlayerId, relic: RelicRef, cards: &mut Vec<CardUid>, options: &CardCreationOptions) -> R {
    let l = ModelRef::Relic(relic);
    if !still_listening(cx.g, l) {
        return Ok(());
    }
    let mut modified = false;
    call_hook!(cx, l, try_modify_card_reward_options(player, cards, options, &mut modified))?;
    if modified {
        call_hook!(cx, l, after_modifying_rewards())?;
    }
    let mut modified = false;
    call_hook!(cx, l, try_modify_card_reward_options_late(player, cards, options, &mut modified))?;
    if modified {
        call_hook!(cx, l, after_modifying_rewards())?;
    }
    Ok(())
}
