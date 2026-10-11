//! Helpers shared by the `monsters-overgrowth` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    // `CreatureCmd.Stun(Owner, ceremonialBeast.StunnedMove, ...)` (called by `PlowPower`).
    r.stun_move(crate::monsters::ceremonial_beast::STUNNED_MOVE, crate::monsters::ceremonial_beast::stunned_move);
}

/// `Creature.SlotName`: the creature's slot in the current encounter, if any.
pub fn slot_name(g: &Game, c: CreatureId) -> Option<&'static str> {
    let slot = g.creature(c).slot;
    if slot < 0 {
        return None;
    }
    g.combat().encounter.and_then(|e| e.def().slots.get(slot as usize).copied())
}

/// `new DamageCmd.Attack(damage).FromMonster(this).Execute(null)`
pub fn attack(cx: &mut Cx, me: CreatureId, damage: i32) -> R {
    DamageCmd::attack(Dec::from_i32(damage)).from_monster(me).execute(cx)?;
    Ok(())
}

/// `DamageCmd.Attack(damage).WithHitCount(hits).FromMonster(this).Execute(null)`
pub fn multi_attack(cx: &mut Cx, me: CreatureId, damage: i32, hits: i32) -> R {
    DamageCmd::attack(Dec::from_i32(damage)).with_hit_count(hits).from_monster(me).execute(cx)?;
    Ok(())
}
