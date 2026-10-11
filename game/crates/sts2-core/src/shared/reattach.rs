//! `ReattachPower` members called from the Decimillipede segment monsters.

use crate::cmd::creature;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::PowerId;
use crate::state::*;
use crate::types::*;

/// `Data.isReviving` (slot of `PowerInst::data`).
pub const IS_REVIVING: usize = 0;

/// `GetOtherSegments()` / `AreAllOtherSegmentsDead()`
pub fn are_all_other_segments_dead(g: &Game, me: PowerRef) -> bool {
    g.teammates_of(me.owner).into_iter().filter(|&c| c != me.owner && g.has_power(c, PowerId::ReattachPower)).all(|s| g.is_dead(s))
}

/// `ReattachPower.DoReattach()`
pub fn do_reattach(cx: &mut Cx, me: PowerRef) -> R {
    if !are_all_other_segments_dead(cx.g, me) {
        cx.power_mut(me).data[IS_REVIVING] = 0;
        let amount = Dec::from_i32(cx.power(me).amount);
        creature::heal(cx, me.owner, amount)?;
    }
    Ok(())
}
