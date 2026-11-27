//! `ModifyVulnerableMultiplier` / `ModifyWeakMultiplier` on PaperPhrog, PaperKrane,
//! CrueltyPower and DebilitatePower, consulted directly by Vulnerable and Weak.

use crate::dotnet::Dec;
use crate::gen::*;
use crate::state::*;
use crate::types::*;

/// `PaperPhrog.ModifyVulnerableMultiplier`; `owner` is the relic owner's creature.
pub fn paper_phrog_vulnerable(owner: CreatureId, target: CreatureId, amount: Dec, props: ValueProp) -> Dec {
    if target == owner {
        return amount;
    }
    if !props.is_powered_attack() {
        return amount;
    }
    amount + crate::dec!(0.25)
}

/// `CrueltyPower.ModifyVulnerableMultiplier`
pub fn cruelty_vulnerable(g: &Game, power: PowerRef, target: CreatureId, amount: Dec, props: ValueProp) -> Dec {
    if target == power.owner {
        return amount;
    }
    if !props.is_powered_attack() {
        return amount;
    }
    amount + Dec::from_i32(g.power(power).amount) / crate::dec!(100)
}

/// `DebilitatePower.ModifyVulnerableMultiplier`
pub fn debilitate_vulnerable(power: PowerRef, target: CreatureId, amount: Dec, props: ValueProp) -> Dec {
    if target != power.owner {
        return amount;
    }
    if !props.is_powered_attack() {
        return amount;
    }
    amount + (amount - Dec::ONE)
}

/// `DebilitatePower.ModifyWeakMultiplier`
pub fn debilitate_weak(power: PowerRef, amount: Dec, props: ValueProp, dealer: Option<CreatureId>) -> Dec {
    if dealer != Some(power.owner) {
        return amount;
    }
    if !props.is_powered_attack() {
        return amount;
    }
    amount - (Dec::ONE - amount)
}

/// `PaperKrane.ModifyWeakMultiplier`; `owner` is the relic owner's creature.
pub fn paper_krane_weak(owner: CreatureId, target: Option<CreatureId>, amount: Dec, props: ValueProp) -> Dec {
    if target != Some(owner) {
        return amount;
    }
    if !props.is_powered_attack() {
        return amount;
    }
    amount - crate::dec!(0.15)
}

/// The Vulnerable multiplier with every direct cross-reference applied (`VulnerablePower.ModifyDamageMultiplicative`).
pub fn vulnerable_multiplier(g: &Game, base: Dec, target: CreatureId, props: ValueProp, dealer: Option<CreatureId>) -> Dec {
    let mut num = base;
    if let Some(d) = dealer {
        if g.creature(d).player.is_some_and(|p| g.has_relic_of(p, RelicId::PaperPhrog)) {
            num = paper_phrog_vulnerable(d, target, num, props);
        }
        if let Some(p) = g.get_power(d, PowerId::CrueltyPower) {
            num = cruelty_vulnerable(g, p, target, num, props);
        }
    }
    if let Some(p) = g.get_power(target, PowerId::DebilitatePower) {
        num = debilitate_vulnerable(p, target, num, props);
    }
    num
}

/// The Weak multiplier with every direct cross-reference applied (`WeakPower.ModifyDamageMultiplicative`).
pub fn weak_multiplier(g: &Game, base: Dec, target: Option<CreatureId>, props: ValueProp, dealer: CreatureId) -> Dec {
    let mut num = base;
    if let Some(t) = target {
        if g.creature(t).player.is_some_and(|p| g.has_relic_of(p, RelicId::PaperKrane)) {
            num = paper_krane_weak(t, target, num, props);
        }
    }
    if let Some(p) = g.get_power(dealer, PowerId::DebilitatePower) {
        num = debilitate_weak(p, num, props, Some(dealer));
    }
    num
}
