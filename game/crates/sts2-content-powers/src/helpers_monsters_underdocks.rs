//! Helpers shared by the `monsters-underdocks` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::ravenous_power;

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    // `CreatureCmd.Stun(Owner, StunnedMove)` in `RavenousPower`.
    r.stun_move(ravenous_power::STUNNED_MOVE, ravenous_power::stunned_move);
}
