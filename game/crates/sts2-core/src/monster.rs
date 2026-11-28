//! Monster move state machines (`MonsterMoveStateMachine`, `MoveState`, `RandomBranchState`,
//! `ConditionalBranchState`) and `MonsterModel`'s move plumbing.
//!
//! A monster class declares a static [`MoveGraph`]; the per-instance position in it lives in
//! [`MonsterInst`]. States are referred to by index.

use std::sync::OnceLock;

use crate::combat;
use crate::dispatch as hook;
use crate::dotnet::linq;
use crate::exec::{Cx, LogEvent, R};
use crate::registry::{monster_b, reg};
use crate::state::*;
use crate::types::*;

pub type MoveFn = fn(&mut Cx, CreatureId, &[CreatureId]) -> R;
pub type CondFn = fn(&Game, CreatureId) -> bool;
pub type WeightFn = fn(&Game, CreatureId) -> f32;
pub type AmtFn = fn(&Game, CreatureId) -> i32;

/// The injected stun state's index.
pub const STUNNED: u8 = 254;

/// An intent's number: fixed, ascension-dependent, or computed.
#[derive(Clone, Copy)]
pub enum Amt {
    Const(i32),
    Asc(AscValue),
    Dyn(AmtFn),
}
impl Amt {
    pub fn get(&self, g: &Game, me: CreatureId) -> i32 {
        match self {
            Amt::Const(v) => *v,
            Amt::Asc(a) => g.asc(*a),
            Amt::Dyn(f) => f(g, me),
        }
    }
}
impl From<i32> for Amt {
    fn from(v: i32) -> Amt {
        Amt::Const(v)
    }
}
impl From<AscValue> for Amt {
    fn from(v: AscValue) -> Amt {
        Amt::Asc(v)
    }
}

/// `AbstractIntent` subclasses (display plus `IntendsToAttack`).
#[derive(Clone, Copy)]
pub enum Intent {
    SingleAttack(Amt),
    /// damage, hit count
    MultiAttack(Amt, Amt),
    DeathBlow(Amt),
    Buff,
    Debuff,
    Defend,
    /// `StatusIntent(cardCount)`
    Status(Amt),
    Summon,
    Stun,
    Sleep,
    Hidden,
    Heal,
    CardDebuff,
    Escape,
    Unknown,
}
impl Intent {
    pub fn is_attack(&self) -> bool {
        matches!(self, Intent::SingleAttack(_) | Intent::MultiAttack(..) | Intent::DeathBlow(_))
    }
}

#[derive(Clone, Copy)]
pub enum Weight {
    Const(f32),
    Dyn(WeightFn),
}

#[derive(Clone, Copy)]
pub struct Branch {
    pub state: u8,
    pub repeat: MoveRepeatType,
    pub max_times: i32,
    pub cooldown: i32,
    pub weight: Weight,
}

pub enum StateKind {
    Move { perform: MoveFn, intents: Vec<Intent>, follow_up: Option<u8>, must_perform_once: bool },
    Random { branches: Vec<Branch> },
    Conditional { branches: Vec<(u8, Option<CondFn>)> },
}

pub struct StateDef {
    pub id: &'static str,
    pub kind: StateKind,
}

pub struct MoveGraph {
    pub states: Vec<StateDef>,
    pub initial: u8,
}

/// Builder used by content: mirrors the statements of `GenerateMoveStateMachine()`.
#[derive(Default)]
pub struct GraphBuilder {
    states: Vec<StateDef>,
    initial: Option<u8>,
}

impl GraphBuilder {
    /// `new MoveState(id, perform, intents...)`
    pub fn mv(&mut self, id: &'static str, perform: MoveFn, intents: Vec<Intent>) -> u8 {
        self.states.push(StateDef { id, kind: StateKind::Move { perform, intents, follow_up: None, must_perform_once: false } });
        (self.states.len() - 1) as u8
    }
    /// `new RandomBranchState(id)`
    pub fn random(&mut self, id: &'static str) -> u8 {
        self.states.push(StateDef { id, kind: StateKind::Random { branches: Vec::new() } });
        (self.states.len() - 1) as u8
    }
    /// `new ConditionalBranchState(id)`
    pub fn conditional(&mut self, id: &'static str) -> u8 {
        self.states.push(StateDef { id, kind: StateKind::Conditional { branches: Vec::new() } });
        (self.states.len() - 1) as u8
    }
    /// `from.FollowUpState = to`
    pub fn follow(&mut self, from: u8, to: u8) {
        match &mut self.states[from as usize].kind {
            StateKind::Move { follow_up, .. } => *follow_up = Some(to),
            _ => panic!("follow() on a non-move state"),
        }
    }
    /// `MustPerformOnceBeforeTransitioning = true`
    pub fn must_perform_once(&mut self, s: u8) {
        match &mut self.states[s as usize].kind {
            StateKind::Move { must_perform_once, .. } => *must_perform_once = true,
            _ => panic!("must_perform_once() on a non-move state"),
        }
    }
    /// `AddBranch(state, cooldown, repeatType, weight)`
    pub fn branch_full(&mut self, branch: u8, state: u8, cooldown: i32, repeat: MoveRepeatType, max_times: i32, weight: Weight) {
        match &mut self.states[branch as usize].kind {
            StateKind::Random { branches } => branches.push(Branch { state, repeat, max_times, cooldown, weight }),
            _ => panic!("branch() on a non-random state"),
        }
    }
    /// `AddBranch(state, repeatType, weight)`
    pub fn branch(&mut self, branch: u8, state: u8, repeat: MoveRepeatType, weight: f32) {
        assert!(repeat != MoveRepeatType::CanRepeatXTimes, "Use branch_times to specify number of repeats");
        self.branch_full(branch, state, 0, repeat, 0, Weight::Const(weight));
    }
    /// `AddBranch(state, repeatType, () => weight)`
    pub fn branch_dyn(&mut self, branch: u8, state: u8, repeat: MoveRepeatType, weight: WeightFn) {
        self.branch_full(branch, state, 0, repeat, 0, Weight::Dyn(weight));
    }
    /// `AddBranch(state, maxRepeats, weight)`
    pub fn branch_times(&mut self, branch: u8, state: u8, max_repeats: i32, weight: f32) {
        self.branch_full(branch, state, 0, MoveRepeatType::CanRepeatXTimes, max_repeats, Weight::Const(weight));
    }
    /// `AddBranch(state, cooldown, repeatType, weight)`
    pub fn branch_cooldown(&mut self, branch: u8, state: u8, cooldown: i32, repeat: MoveRepeatType, weight: f32) {
        self.branch_full(branch, state, cooldown, repeat, 0, Weight::Const(weight));
    }
    /// `conditional.AddState(state, condition)`
    pub fn cond(&mut self, branch: u8, state: u8, condition: CondFn) {
        match &mut self.states[branch as usize].kind {
            StateKind::Conditional { branches } => branches.push((state, Some(condition))),
            _ => panic!("cond() on a non-conditional state"),
        }
    }
    /// `new MonsterMoveStateMachine(states, initialState)`
    pub fn initial(&mut self, s: u8) {
        self.initial = Some(s);
    }
    pub fn finish(self) -> MoveGraph {
        MoveGraph { initial: self.initial.expect("initial state not set"), states: self.states }
    }
}

impl MoveGraph {
    pub fn build(f: impl FnOnce(&mut GraphBuilder)) -> MoveGraph {
        let mut b = GraphBuilder::default();
        f(&mut b);
        b.finish()
    }
    pub fn index_of(&self, id: &str) -> Option<u8> {
        self.states.iter().position(|s| s.id == id).map(|i| i as u8)
    }
    pub fn is_move(&self, s: u8) -> bool {
        s == STUNNED || matches!(self.states[s as usize].kind, StateKind::Move { .. })
    }
    pub fn id(&self, s: u8) -> &'static str {
        if s == STUNNED {
            "STUNNED"
        } else {
            self.states[s as usize].id
        }
    }
}

/// Declares a lazily built static [`MoveGraph`]:
/// `graph!(|b| { let a = b.mv(...); ...; b.initial(a); })`.
#[macro_export]
macro_rules! graph {
    (|$b:ident| $body:block) => {{
        static G: std::sync::OnceLock<$crate::monster::MoveGraph> = std::sync::OnceLock::new();
        G.get_or_init(|| $crate::monster::MoveGraph::build(|$b: &mut $crate::monster::GraphBuilder| $body))
    }};
}

fn unported_move(_: &mut Cx, _: CreatureId, _: &[CreatureId]) -> R {
    Ok(())
}

/// Graph used by scaffolded monsters that have not been ported: a single no-op move.
pub fn unported_graph() -> &'static MoveGraph {
    static G: OnceLock<MoveGraph> = OnceLock::new();
    G.get_or_init(|| {
        MoveGraph::build(|b| {
            let m = b.mv("UNPORTED_MOVE", unported_move, vec![Intent::Unknown]);
            b.follow(m, m);
            b.initial(m);
        })
    })
}

pub fn graph_of(g: &Game, me: CreatureId) -> &'static MoveGraph {
    monster_b(g.monster(me).id).graph(g, me)
}

// ------------------------------------------------------------------ state machine

fn should_appear_in_logs(graph: &MoveGraph, s: u8) -> bool {
    graph.is_move(s)
}

/// `MonsterState.CanTransitionAway`
fn can_transition_away(g: &Game, me: CreatureId, graph: &MoveGraph, s: u8) -> bool {
    let must = if s == STUNNED {
        true
    } else {
        matches!(graph.states[s as usize].kind, StateKind::Move { must_perform_once: true, .. })
    };
    if must {
        g.monster(me).performed_at_least_once
    } else {
        true
    }
}

/// `RandomBranchState.GetStateWeight`
fn state_weight(g: &Game, me: CreatureId, graph: &MoveGraph, b: &Branch) -> f32 {
    let log = &g.monster(me).log;
    let mut num = 1f32;
    if b.repeat == MoveRepeatType::UseOnlyOnce {
        if log.contains(&b.state) {
            num = 0.0;
        }
    } else if b.repeat != MoveRepeatType::CanRepeatForever {
        let num2 = if b.repeat == MoveRepeatType::CannotRepeat { 1f32 } else { b.max_times as f32 };
        num = if (log.len() as f32) < num2 { 1.0 } else { 0.0 };
        let mut num3 = 0usize;
        while (log.len() as f32) >= num2 && (num3 as f32) < num2 && log.len() > num3 {
            if log[log.len() - 1 - num3] != b.state {
                num = 1.0;
                break;
            }
            num3 += 1;
        }
    }
    if b.cooldown > 0 && log.iter().rev().filter(|s| graph.is_move(**s)).take(b.cooldown as usize).any(|s| *s == b.state) {
        return 0.0;
    }
    let w = match b.weight {
        Weight::Const(w) => w,
        Weight::Dyn(f) => f(g, me),
    };
    num * w
}

/// `MonsterState.GetNextState(owner, rng)`
fn next_state(g: &mut Game, me: CreatureId, graph: &MoveGraph, s: u8) -> u8 {
    if s == STUNNED {
        return g.monster(me).stunned_follow_up.expect("No valid followup state.");
    }
    match &graph.states[s as usize].kind {
        StateKind::Move { follow_up, .. } => follow_up.unwrap_or_else(|| panic!("No valid followup state for {}.", graph.states[s as usize].id)),
        StateKind::Random { branches } => {
            let weights: Vec<f32> = branches.iter().map(|b| state_weight(g, me, graph, b)).collect();
            let max = linq::sum_f32(weights.iter().copied());
            let mut num = g.rng(Stream::MonsterAi).next_float(max);
            for (b, w) in branches.iter().zip(weights.iter()) {
                // The C# re-evaluates the weight here; weights are pure, so the cached value is identical.
                num -= *w;
                if num <= 0.0 {
                    return b.state;
                }
            }
            panic!("No valid state found in RandomBranchState {}!", graph.states[s as usize].id);
        }
        StateKind::Conditional { branches } => {
            for (state, cond) in branches {
                if cond.is_none_or(|c| c(g, me)) {
                    return *state;
                }
            }
            panic!("No valid next state found in {}.", graph.states[s as usize].id);
        }
    }
}

/// `MonsterState.GetNextState(owner, owner.Monster.RunRng.MonsterAi)` of `state`, as a state id
/// (a random branch draws from the MonsterAi stream; a move returns its follow-up).
pub fn next_state_id(g: &mut Game, me: CreatureId, state: u8) -> &'static str {
    let graph = graph_of(g, me);
    let next = next_state(g, me, graph, state);
    graph.id(next)
}

/// `MonsterMoveStateMachine.ForceCurrentState(state)`
pub fn force_current_state(g: &mut Game, me: CreatureId, state: u8) {
    set_current_state(g, me, state);
}

/// `MonsterMoveStateMachine.SetCurrentState` (`OnExitState` resets the per-state performed flag).
fn set_current_state(g: &mut Game, me: CreatureId, s: u8) {
    let m = g.monster_mut(me);
    m.performed_at_least_once = false;
    m.current = Some(s);
}

/// `MonsterModel.SetUpForCombat()`
pub fn set_up_for_combat(g: &mut Game, me: CreatureId) {
    let graph = graph_of(g, me);
    let m = g.monster_mut(me);
    m.current = Some(graph.initial);
    m.next_move = None;
    m.performed_first_move = false;
    m.performed_at_least_once = false;
    m.log.clear();
    if should_appear_in_logs(graph, graph.initial) {
        m.log.push(graph.initial);
    }
    m.spawned_this_turn = true;
}

/// `MonsterModel.RollMove(targets)`
pub fn roll_move(g: &mut Game, me: CreatureId) {
    let graph = graph_of(g, me);
    let cur = g.monster(me).current.expect("Cannot find next move state when current state is null.");
    let blocked = !can_transition_away(g, me, graph, cur) || (!g.monster(me).performed_first_move && graph.is_move(cur));
    if !blocked {
        let mut logged: Option<u8> = None;
        let mut cur = cur;
        loop {
            let next = next_state(g, me, graph, cur);
            set_current_state(g, me, next);
            cur = next;
            if logged.is_none() && should_appear_in_logs(graph, cur) {
                logged = Some(cur);
            }
            if graph.is_move(cur) {
                break;
            }
        }
        if let Some(l) = logged {
            g.monster_mut(me).log.push(l);
        }
    }
    let cur = g.monster(me).current.expect("current");
    assert!(graph.is_move(cur), "{} is not a valid move state", graph.id(cur));
    g.monster_mut(me).next_move = Some(cur);
}

/// `MonsterModel.SetMoveImmediate(state, forceTransition)`
pub fn set_move_immediate(g: &mut Game, me: CreatureId, state: u8, force: bool) {
    let graph = graph_of(g, me);
    let can = match g.monster(me).next_move {
        // The default `UNSET_MOVE` can always be left.
        None => true,
        Some(nm) => {
            // `NextMove.CanTransitionAway` reads the move object's own flag; it is the current state.
            can_transition_away(g, me, graph, nm)
        }
    };
    if can || force {
        g.monster_mut(me).next_move = Some(state);
        set_current_state(g, me, state);
    }
}

/// `SetMoveImmediate` by state id.
pub fn set_move_immediate_by_id(g: &mut Game, me: CreatureId, id: &str, force: bool) {
    let s = graph_of(g, me).index_of(id).unwrap_or_else(|| panic!("no move state {id}"));
    set_move_immediate(g, me, s, force);
}

/// `Creature.StunInternal(stunMove, nextMoveId)` with the default (no-op) stun move.
pub fn stun_internal(g: &mut Game, me: CreatureId, next_move: Option<&str>) {
    stun_internal_with(g, me, None, next_move)
}

/// `Creature.StunInternal(stunMove, nextMoveId)`; `stun_move` names a registered stun move.
pub fn stun_internal_with(g: &mut Game, me: CreatureId, stun_move: Option<&'static str>, next_move: Option<&str>) {
    if !g.creature(me).in_combat || g.is_dead(me) {
        return;
    }
    let graph = graph_of(g, me);
    let follow = match next_move {
        Some(id) if !id.is_empty() => graph.index_of(id).unwrap_or_else(|| panic!("no move state {id}")),
        _ => *g.monster(me).log.last().expect("state log is empty"),
    };
    // SetMoveImmediate(state) is refused if the current move cannot be left yet.
    let can = match g.monster(me).next_move {
        None => true,
        Some(nm) => can_transition_away(g, me, graph, nm),
    };
    if can {
        let key = stun_move.map(crate::dotnet::hash::deterministic_hash_code);
        let m = g.monster_mut(me);
        m.stunned_follow_up = Some(follow);
        m.injected_revive = false;
        m.stun_move = key;
        m.next_move = Some(STUNNED);
        set_current_state(g, me, STUNNED);
    }
}

/// `Creature.IsStunned`
pub fn is_stunned(g: &Game, me: CreatureId) -> bool {
    g.creature(me).monster.as_ref().is_some_and(|m| m.next_move == Some(STUNNED) && !m.injected_revive)
}

/// `Monster.SetMoveImmediate(new MoveState("REVIVE_MOVE", move, new HealIntent()) { FollowUpStateId,
/// MustPerformOnceBeforeTransitioning = true })`: injects a one-off revive move (a registered stun
/// move named `move_name`) that works on a dead creature. `follow_up` defaults to the last logged state.
pub fn set_revive_move_immediate(g: &mut Game, me: CreatureId, move_name: &'static str, follow_up: Option<u8>) {
    let graph = graph_of(g, me);
    let follow = follow_up.unwrap_or_else(|| *g.monster(me).log.last().expect("state log is empty"));
    // SetMoveImmediate(state) is refused if the current move cannot be left yet.
    let can = match g.monster(me).next_move {
        None => true,
        Some(nm) => can_transition_away(g, me, graph, nm),
    };
    if can {
        let m = g.monster_mut(me);
        m.stunned_follow_up = Some(follow);
        m.injected_revive = true;
        m.stun_move = Some(crate::dotnet::hash::deterministic_hash_code(move_name));
        m.next_move = Some(STUNNED);
        set_current_state(g, me, STUNNED);
    }
}

/// `MonsterModel.IntendsToAttack`
pub fn intends_to_attack(g: &Game, me: CreatureId) -> bool {
    intents(g, me).iter().any(|i| i.is_attack())
}

/// `NextMove.Intents`
pub fn intents(g: &Game, me: CreatureId) -> Vec<Intent> {
    let Some(m) = g.creature(me).monster.as_ref() else { return Vec::new() };
    match m.next_move {
        None => Vec::new(),
        Some(STUNNED) if g.monster(me).injected_revive => vec![Intent::Heal],
        Some(STUNNED) => vec![Intent::Stun],
        Some(s) => match &graph_of(g, me).states[s as usize].kind {
            StateKind::Move { intents, .. } => intents.clone(),
            _ => Vec::new(),
        },
    }
}

/// `MonsterModel.PerformMove()`
pub fn perform_move(cx: &mut Cx, me: CreatureId) -> R {
    if !cx.creature(me).in_combat {
        return Ok(());
    }
    let graph = graph_of(cx.g, me);
    let mv = cx.monster(me).next_move.expect("No move has been set for the monster");
    crate::coverage::hit(crate::coverage::Kind::Monster, cx.monster(me).id as usize);
    {
        let m = cx.monster_mut(me);
        m.is_performing_move = true;
        // MoveState.PerformMove sets `_performedAtLeastOnce` before running the move.
        m.performed_at_least_once = true;
    }
    if cx.x.log_enabled {
        let move_id = if mv == STUNNED { "STUNNED" } else { graph.states[mv as usize].id };
        let monster = cx.monster(me).id;
        cx.log(LogEvent::MonsterMove { creature: me, move_idx: mv, monster, move_id: std::borrow::Cow::Borrowed(move_id) });
    }
    let targets = cx.player_creatures();
    let entered = cx.cause_enter(ModelRef::Monster(me));
    let r = if mv == STUNNED {
        match cx.monster(me).stun_move {
            Some(key) => {
                let f = *reg().stun_moves.get(&key).expect("stun move not registered");
                f(cx, me, &targets)
            }
            None => Ok(()),
        }
    } else {
        let perform = match &graph.states[mv as usize].kind {
            StateKind::Move { perform, .. } => *perform,
            _ => panic!("next move is not a move state"),
        };
        perform(cx, me, &targets)
    };
    cx.cause_leave(entered);
    r?;
    cx.monster_mut(me).performed_first_move = true;
    cx.history_add(Some(me), HistoryKind::MonsterPerformedMove { monster: me, move_idx: mv });
    cx.monster_mut(me).is_performing_move = false;
    if cx.is_dead(me) && cx.creature(me).in_combat && hook::should_creature_be_removed_from_combat_after_death(cx.g, me) {
        combat::state_remove_creature(cx.g, me, true);
    }
    Ok(())
}

/// Convenience for move bodies: `AscensionHelper.GetValueIfAscension`.
#[inline]
pub fn asc(cx: &Cx, v: AscValue) -> i32 {
    cx.g.asc(v)
}

/// `Creature.SlotName`: the creature's slot in the current encounter, if it has one.
pub fn slot_name(g: &Game, c: CreatureId) -> Option<&'static str> {
    let slot = g.creature(c).slot;
    if slot < 0 {
        return None;
    }
    crate::combat::slots_encounter(g).and_then(|e| e.def().slots.get(slot as usize).copied())
}

/// `DamageCmd.Attack(damage).FromMonster(this).Execute(null)`
pub fn attack(cx: &mut Cx, me: CreatureId, damage: i32) -> R {
    crate::cmd::attack::attack(crate::dotnet::Dec::from_i32(damage)).from_monster(me).execute(cx)?;
    Ok(())
}

/// `DamageCmd.Attack(damage).WithHitCount(hits).FromMonster(this).Execute(null)`
pub fn multi_attack(cx: &mut Cx, me: CreatureId, damage: i32, hits: i32) -> R {
    crate::cmd::attack::attack(crate::dotnet::Dec::from_i32(damage)).with_hit_count(hits).from_monster(me).execute(cx)?;
    Ok(())
}
