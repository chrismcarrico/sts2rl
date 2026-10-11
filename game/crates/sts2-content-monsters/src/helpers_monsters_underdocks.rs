//! Helpers shared by the `monsters-underdocks` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::lagavulin_matriarch;

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    // `CreatureCmd.Stun(Owner, monster.WakeUpMove, "SLASH_MOVE")` in `AsleepPower`.
    r.stun_move(lagavulin_matriarch::WAKE_UP_MOVE, lagavulin_matriarch::wake_up_move);
}
