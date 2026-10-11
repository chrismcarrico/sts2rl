//! Helpers shared by the `monsters-glory` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `Creature.SlotName`: the creature's slot in the current encounter, if any.
pub fn slot_name(g: &Game, c: CreatureId) -> Option<&'static str> {
    let slot = g.creature(c).slot;
    if slot < 0 {
        return None;
    }
    g.combat().encounter.and_then(|e| e.def().slots.get(slot as usize).copied())
}
