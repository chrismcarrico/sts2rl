//! Helpers shared by the `necrobinder` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `creature.PetOwner?.Creature`: the player's creature for a pet, else `None`.
pub fn pet_owner_creature(g: &Game, creature: CreatureId) -> Option<CreatureId> {
    g.pet_owner_creature(creature)
}
