//! Public members of the Hive monsters that their powers call (`tunneler.GetStunned()`,
//! `louseProgenitor.Curled = true`, `slumberingBeetle.WakeUpMove(..)`, ...): the monsters' state
//! slots and the names their custom stun moves are registered under.

use crate::cmd::power;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::state::*;

/// `Tunneler._isStunned`
pub const TUNNELER_IS_STUNNED: usize = 0;
/// `Tunneler.StillDizzyMove` as a registered stun move (used by `BurrowedPower`).
pub const TUNNELER_STILL_DIZZY_MOVE: &str = "Tunneler.StillDizzyMove";
/// `LouseProgenitor._curled`
pub const LOUSE_PROGENITOR_CURLED: usize = 0;
/// `ThievingHopper._isHovering`
pub const THIEVING_HOPPER_IS_HOVERING: usize = 0;
/// `BowlbugRock._isOffBalance`
pub const BOWLBUG_ROCK_IS_OFF_BALANCE: usize = 0;
/// `BowlbugRock.DizzyMove` as a registered stun move (`CreatureCmd.Stun(Creature, DizzyMove)`).
pub const BOWLBUG_ROCK_DIZZY_MOVE: &str = "BowlbugRock.DizzyMove";
/// `SlumberingBeetle._isAwake`
pub const SLUMBERING_BEETLE_IS_AWAKE: usize = 0;
/// `SlumberingBeetle.WakeUpMove` as a registered stun move (used by `SlumberPower`).
pub const SLUMBERING_BEETLE_WAKE_UP_MOVE: &str = "SlumberingBeetle.WakeUpMove";

/// `SlumberingBeetle.WakeUpMove(_)`: the registered stun move's body, also called directly by
/// `SlumberPower.AfterSideTurnEnd`.
pub fn slumbering_beetle_wake_up_move(cx: &mut Cx, beetle: CreatureId) -> R {
    cx.monster_mut(beetle).state[SLUMBERING_BEETLE_IS_AWAKE] = 1;
    if cx.has_power(beetle, PowerId::PlatingPower) {
        let p = cx.get_power(beetle, PowerId::PlatingPower).expect("PlatingPower");
        power::remove(cx, p)?;
    }
    Ok(())
}
