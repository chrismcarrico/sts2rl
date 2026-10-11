//! Shims reproducing .NET runtime behaviour that leaks into gameplay outcomes.
pub mod dec;
pub mod grabbag;
pub mod hash;
pub mod introsort;
pub mod linq;
pub mod rng;
pub mod round;
pub mod slotset;

pub use dec::Dec;
pub use rng::Rng;
