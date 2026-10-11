//! Orb queue (`OrbQueue`) and `OrbCmd`. Completed with the Defect mechanics milestone.

use crate::exec::{Cx, R};

/// `OrbQueue.AfterTurnStart`
pub fn after_turn_start(_cx: &mut Cx) -> R {
    Ok(())
}

/// `OrbQueue.BeforeTurnEnd`
pub fn before_turn_end(_cx: &mut Cx) -> R {
    Ok(())
}
