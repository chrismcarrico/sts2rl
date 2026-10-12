//! Helpers shared by the `monsters-glory` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `Creature.SlotName`: the creature's slot in the current encounter, if any.
pub fn slot_name(g: &Game, c: CreatureId) -> Option<&'static str> {
    monster::slot_name(g, c)
}
