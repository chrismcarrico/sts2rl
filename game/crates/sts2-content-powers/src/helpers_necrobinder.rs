//! Helpers shared by the `necrobinder` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;
use sts2_core::run::types::Reward;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `creature.PetOwner?.Creature`: the player's creature for a pet, else `None`.
pub fn pet_owner_creature(g: &Game, creature: CreatureId) -> Option<CreatureId> {
    g.pet_owner_creature(creature)
}

/// `PowerModel.GetTypeForAmount(customAmount)`
pub fn type_for_amount(g: &Game, p: PowerRef, amount: Dec) -> PowerType {
    PowerCmd::type_for_amount(g, p, amount)
}

/// `CombatRoom.AddExtraReward(player, reward)` for the combat that is ending: the rewards of an
/// event-started combat are carried by `AfterCombat::Event`, those of a map combat by `Run::extra_rewards`.
pub fn add_extra_reward(g: &mut Game, reward: Reward) {
    run::add_extra_reward(g, reward)
}
