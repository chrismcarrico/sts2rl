//! Read-only query helpers for user interfaces (the TUI): previewed card numbers, monster
//! intents with their final damage, display orderings. Nothing here mutates the game.

use crate::dispatch::{self as hook, CardPreviewMode, DamageHooks};
use crate::dotnet::Dec;
use crate::gen::*;
use crate::monster::{self, Intent, StateKind, STUNNED};
use crate::registry::{power_b, relic_b};
use crate::state::*;
use crate::types::*;
use crate::vars;

/// One dynamic var of a card as the card face shows it.
#[derive(Clone, Copy)]
pub struct VarView {
    pub key: Var,
    pub kind: VarKind,
    /// The number printed on the card (after Strength, Vulnerable, Dexterity, ... where they apply).
    pub value: Dec,
    /// The number it is compared against for highlighting.
    pub base: Dec,
}

fn has_var(c: &CardInst, key: Var) -> bool {
    c.var_index(key).is_some()
}

/// `CardModel.UpdateDynamicVarPreview`: every dynamic var of `card` with its previewed value
/// against `target` (or against no particular target).
pub fn card_vars(g: &Game, card: CardUid, target: Option<CreatureId>) -> Vec<VarView> {
    let c = g.card(card);
    let def = c.def();
    let mut out = Vec::with_capacity(def.vars.len());
    for (i, v) in def.vars.iter().enumerate() {
        let own = c.vars.get(i).copied().unwrap_or(v.base);
        let calc_ok = has_var(c, Var::CalculationBase)
            && has_var(c, if v.kind == VarKind::CalculatedDamage { Var::ExtraDamage } else { Var::CalculationExtra });
        let (value, base) = match v.kind {
            VarKind::Damage | VarKind::OstyDamage => (vars::preview_damage(g, card, v.key, target), own),
            VarKind::CalculatedDamage if calc_ok => (vars::preview_damage(g, card, v.key, target), vars::calculate(g, card, v.key, target)),
            VarKind::Block => (vars::preview_block(g, card, v.key), own),
            VarKind::CalculatedBlock if calc_ok => (vars::preview_block(g, card, v.key), vars::calculate(g, card, v.key, None)),
            VarKind::Calculated if calc_ok => {
                let x = vars::calculate(g, card, v.key, target);
                (x, x)
            }
            _ => (own, own),
        };
        out.push(VarView { key: v.key, kind: v.kind, value, base });
    }
    out
}

/// One intent of a monster's next move, with attack numbers resolved against the player.
#[derive(Clone, Copy)]
pub struct IntentView {
    pub intent: Intent,
    /// Damage per hit after all modifiers (attacks only).
    pub damage: Option<i32>,
    /// Number of hits (attacks only).
    pub hits: Option<i32>,
}

/// `AttackIntent.GetSingleDamage`: a move's damage as it would land on the player right now.
pub fn intent_damage(g: &Game, me: CreatureId, base: i32) -> i32 {
    if !hook::in_progress(g) {
        return base;
    }
    hook::modify_damage(g, Some(CreatureId::PLAYER), Some(me), Dec::from_i32(base), ValueProp::MOVE, None, DamageHooks::ALL, CardPreviewMode::None)
        .0
        .max(Dec::ZERO)
        .trunc_i32()
}

/// The intents of `me`'s next move.
pub fn monster_intents(g: &Game, me: CreatureId) -> Vec<IntentView> {
    monster::intents(g, me)
        .into_iter()
        .map(|intent| {
            let (damage, hits) = match intent {
                Intent::SingleAttack(a) | Intent::DeathBlow(a) => (Some(intent_damage(g, me, a.get(g, me))), Some(1)),
                Intent::MultiAttack(a, n) => (Some(intent_damage(g, me, a.get(g, me))), Some(n.get(g, me))),
                _ => (None, None),
            };
            IntentView { intent, damage, hits }
        })
        .collect()
}

/// Total damage the enemies intend to deal this turn.
pub fn incoming_damage(g: &Game) -> i32 {
    let Some(c) = g.combat.as_deref() else { return 0 };
    c.enemies
        .iter()
        .filter(|e| g.is_alive(**e) && g.creature(**e).is_monster())
        .flat_map(|e| monster_intents(g, *e))
        .map(|i| i.damage.unwrap_or(0) * i.hits.unwrap_or(0).max(0))
        .sum()
}

/// The state id of `me`'s next move (`"STUNNED"` while stunned).
pub fn monster_move_id(g: &Game, me: CreatureId) -> Option<&'static str> {
    let m = g.creature(me).monster.as_ref()?;
    let s = m.next_move?;
    if s == STUNNED {
        return Some("STUNNED");
    }
    let graph = monster::graph_of(g, me);
    graph.states.get(s as usize).map(|st| st.id)
}

/// Every move state id of `me`'s move graph (for a bestiary-style listing).
pub fn monster_move_ids(g: &Game, me: CreatureId) -> Vec<&'static str> {
    if g.creature(me).monster.is_none() {
        return Vec::new();
    }
    monster::graph_of(g, me).states.iter().filter(|s| matches!(s.kind, StateKind::Move { .. })).map(|s| s.id).collect()
}

/// The draw pile as the game shows it: sorted by rarity then id, so the order is not revealed.
pub fn sorted_draw_pile(g: &Game) -> Vec<CardUid> {
    let Some(c) = g.combat.as_deref() else { return Vec::new() };
    let mut list = c.draw.clone();
    list.sort_by(|a, b| {
        let (ca, cb) = (g.card(*a), g.card(*b));
        (ca.rarity() as u8).cmp(&(cb.rarity() as u8)).then(ca.id.sort_rank().cmp(&cb.id.sort_rank()))
    });
    list
}

/// A power's displayed amount and (possibly computed) type.
pub fn power_display(g: &Game, p: PowerRef) -> (i32, PowerType) {
    let b = power_b(g.power(p).id);
    (b.display_amount(g, p), b.power_type(g, p))
}

/// The counter shown on a relic, if it has one.
pub fn relic_counter(g: &Game, r: RelicRef) -> Option<i32> {
    let inst = g.relic(r)?;
    relic_b(inst.id).display_amount(g, r)
}

/// Whether a relic is shown as used up.
pub fn relic_used_up(g: &Game, r: RelicRef) -> bool {
    g.relic(r).is_some_and(|inst| relic_b(inst.id).is_used_up(g, r))
}
