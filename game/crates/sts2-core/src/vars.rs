//! Dynamic-var helpers: calculated vars and damage/block previews.

use crate::dispatch::{self as hook, CardPreviewMode, DamageHooks};
use crate::dotnet::Dec;
use crate::gen::*;
use crate::registry::{card_b, enchantment_b};
use crate::state::*;
use crate::types::*;

/// `CalculatedVar.Calculate(target)`: `base + extra * multiplier(card, target)`.
/// The multiplier is 0 outside of an in-progress combat.
pub fn calculate(g: &Game, card: CardUid, key: Var, target: Option<CreatureId>) -> Dec {
    let c = g.card(card);
    let in_combat_pile = c.pile.is_combat_pile();
    let mult = if hook::in_progress(g) && in_combat_pile { card_b(c.id).calc_multiplier(g, card, key, target) } else { Dec::ZERO };
    let base = c.var(Var::CalculationBase);
    let extra_key = if c.var_def(key).kind == VarKind::CalculatedDamage { Var::ExtraDamage } else { Var::CalculationExtra };
    base + c.var(extra_key) * mult
}

/// `CalculatedVar` resolved to an int (`(int)DynamicVars["CalculatedHits"].Calculate(target)`).
pub fn calculate_int(g: &Game, card: CardUid, key: Var, target: Option<CreatureId>) -> i32 {
    calculate(g, card, key, target).trunc_i32()
}

/// The value a card's damage var would deal to `target` right now (the number shown on the card).
pub fn preview_damage(g: &Game, card: CardUid, key: Var, target: Option<CreatureId>) -> Dec {
    let c = g.card(card);
    let def = c.var_def(key);
    let base = if matches!(def.kind, VarKind::CalculatedDamage) { calculate(g, card, key, target) } else { c.var(key) };
    let in_play = matches!(c.pile, PileType::Hand | PileType::Play) && g.in_combat();
    if in_play {
        let dealer = if def.from_osty || def.kind == VarKind::OstyDamage { g.osty_of(c.owner) } else { Some(c.owner.creature()) };
        let mode = if target.is_none() { CardPreviewMode::MultiCreatureTargeting } else { CardPreviewMode::Normal };
        hook::modify_damage(g, target, dealer, base, def.props, Some(card), DamageHooks::ALL, mode).0.max(Dec::ZERO)
    } else {
        let mut num = base;
        if let Some(e) = &c.enchant {
            let b = enchantment_b(e.id);
            num += b.enchant_damage_additive(g, card, num, def.props);
            num *= b.enchant_damage_multiplicative(g, card, num, def.props);
        }
        num.max(Dec::ZERO)
    }
}

/// The block a card's block var would grant right now.
pub fn preview_block(g: &Game, card: CardUid, key: Var) -> Dec {
    let c = g.card(card);
    let def = c.var_def(key);
    let base = if matches!(def.kind, VarKind::CalculatedBlock) { calculate(g, card, key, None) } else { c.var(key) };
    let in_play = matches!(c.pile, PileType::Hand | PileType::Play) && g.in_combat();
    if in_play {
        hook::modify_block(g, c.owner.creature(), base, def.props, Some(card), None).0
    } else {
        let mut num = base;
        if let Some(e) = &c.enchant {
            let b = enchantment_b(e.id);
            num += b.enchant_block_additive(g, card, num);
            num *= b.enchant_block_multiplicative(g, card, num);
        }
        num
    }
}
