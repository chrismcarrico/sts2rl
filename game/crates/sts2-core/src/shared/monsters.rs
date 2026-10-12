//! Public members of monsters that their powers call (the powers live in another crate): state
//! slots and the names their custom stun moves are registered under. The Hive ones are in
//! [`super::hive`].

/// `CeremonialBeast` (used by `PlowPower`)
pub mod ceremonial_beast {
    /// `IsInSecondPhase`: set by `SetStunned()`.
    pub const IS_IN_SECOND_PHASE: usize = 0;
    /// `StunnedMove` as a registered stun move.
    pub const STUNNED_MOVE: &str = "CeremonialBeast.StunnedMove";
    /// `BeastCryState.StateId`
    pub const BEAST_CRY_STATE_ID: &str = "BEAST_CRY_MOVE";
}

/// `LagavulinMatriarch` (used by `AsleepPower`)
pub mod lagavulin_matriarch {
    /// `IsAwake`
    pub const IS_AWAKE: usize = 0;
    /// `WakeUpMove` as a registered stun move.
    pub const WAKE_UP_MOVE: &str = "LagavulinMatriarch.WakeUpMove";
}
