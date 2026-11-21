//! What an agent sees and does, on top of the simulator: an [`obs::Observation`] of the visible
//! game, a fixed numbering of every action ([`actions`]) and a padded tensor form of the
//! observation ([`encode`]). No Python here; `sts2-py` binds it.

pub mod actions;
pub mod encode;
pub mod obs;
pub mod play;

pub use obs::{observe, observe_for, Observation};
