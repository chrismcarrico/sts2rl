//! Helpers shared between content classes. Content never calls other content directly:
//! when a C# class calls a method on another model class, that method lives here.

pub mod dampen;
pub mod doom;
pub mod hive;
pub mod mad_science;
pub mod monsters;
pub mod multipliers;
pub mod reattach;
pub mod relics;
pub mod shiv;
pub mod soul;
pub mod swipe;
pub mod temporary;
pub mod wither;
