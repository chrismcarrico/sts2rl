//! `DoomPower`'s public members, called by cards as well as by the power itself.

use crate::cmd::creature;
use crate::dispatch as hook;
use crate::exec::{Cx, R};
use crate::gen::PowerId;
use crate::state::*;

/// `DoomPower.IsOwnerDoomed()`: `Owner.CurrentHp <= Amount`.
pub fn is_owner_doomed(g: &Game, p: PowerRef) -> bool {
    g.creature(p.owner).hp <= g.power(p).amount
}

/// `DoomPower.GetDoomedCreatures(creatures)`
pub fn doomed_creatures(g: &Game, creatures: &[CreatureId]) -> Vec<CreatureId> {
    creatures.iter().copied().filter(|&c| g.get_power(c, PowerId::DoomPower).is_some_and(|p| is_owner_doomed(g, p))).collect()
}

/// `DoomPower.DoomKill(creatures)`
pub fn doom_kill(cx: &mut Cx, creatures: &[CreatureId]) -> R {
    if creatures.is_empty() {
        return Ok(());
    }
    for &c in creatures {
        creature::kill(cx, c, false)?;
    }
    hook::after_died_to_doom(cx, creatures)
}
