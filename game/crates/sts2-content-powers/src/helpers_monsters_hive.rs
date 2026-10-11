//! Helpers shared by the `monsters-hive` package's classes in this crate (owned by that package).
//!
//! The hive powers call public members of hive monsters (`tunneler.GetStunned()`,
//! `louseProgenitor.Curled = true`, ...). The monsters live in another crate, so the powers
//! write the monster's documented state slot directly; the constants below mirror the slot
//! constants exported by the monster files (`sts2-content-monsters/src/monsters/*.rs`).
//! Custom stun moves are registered by name in the monsters crate's `helpers_monsters_hive.rs`.

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `Tunneler._isStunned` (`tunneler::IS_STUNNED`).
pub const TUNNELER_IS_STUNNED: usize = 0;
/// `Tunneler.StillDizzyMove` as a registered stun move.
pub const TUNNELER_STILL_DIZZY_MOVE: &str = "Tunneler.StillDizzyMove";
/// `LouseProgenitor._curled` (`louse_progenitor::CURLED`).
pub const LOUSE_PROGENITOR_CURLED: usize = 0;
/// `ThievingHopper._isHovering` (`thieving_hopper::IS_HOVERING`).
pub const THIEVING_HOPPER_IS_HOVERING: usize = 0;
/// `BowlbugRock._isOffBalance` (`bowlbug_rock::IS_OFF_BALANCE`).
pub const BOWLBUG_ROCK_IS_OFF_BALANCE: usize = 0;
/// `SlumberingBeetle._isAwake` (`slumbering_beetle::IS_AWAKE`).
pub const SLUMBERING_BEETLE_IS_AWAKE: usize = 0;
/// `SlumberingBeetle.WakeUpMove` as a registered stun move.
pub const SLUMBERING_BEETLE_WAKE_UP_MOVE: &str = "SlumberingBeetle.WakeUpMove";

/// `SlumberingBeetle.WakeUpMove(_)`, called directly by `SlumberPower.AfterSideTurnEnd`.
/// The same body is the stun move registered by the monsters crate.
pub fn slumbering_beetle_wake_up_move(cx: &mut Cx, beetle: CreatureId) -> R {
    cx.monster_mut(beetle).state[SLUMBERING_BEETLE_IS_AWAKE] = 1;
    if cx.has_power(beetle, PowerId::PlatingPower) {
        let p = cx.get_power(beetle, PowerId::PlatingPower).expect("PlatingPower");
        PowerCmd::remove(cx, p)?;
    }
    Ok(())
}

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}
