//! Helpers shared by the `monsters-overgrowth` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    // `CreatureCmd.Stun(Owner, ceremonialBeast.StunnedMove, ...)` (called by `PlowPower`).
    r.stun_move(crate::monsters::ceremonial_beast::STUNNED_MOVE, crate::monsters::ceremonial_beast::stunned_move);
}
