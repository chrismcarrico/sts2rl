//! Helpers shared by the `necrobinder` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;
use sts2_core::run::types::{AfterCombat, Reward};

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `creature.PetOwner?.Creature`: the player's creature for a pet, else `None`.
pub fn pet_owner_creature(g: &Game, creature: CreatureId) -> Option<CreatureId> {
    if g.creature(creature).is_pet {
        Some(g.player_creature())
    } else {
        None
    }
}

/// `PowerModel.GetTypeForAmount(customAmount)`
pub fn type_for_amount(g: &Game, p: PowerRef, amount: Dec) -> PowerType {
    let def = g.power(p).id.def();
    let ty = power_b(def.id).power_type(g, p);
    if def.stack == PowerStackType::Counter && def.allow_negative && amount < Dec::ZERO {
        return PowerType::Debuff;
    }
    if !def.allow_negative && ty == PowerType::Debuff && amount < Dec::ZERO {
        return PowerType::Buff;
    }
    ty
}

/// `CombatRoom.AddExtraReward(player, reward)` for the combat that is ending: the rewards of an
/// event-started combat are carried by `AfterCombat::Event`, those of a map combat by `Run::extra_rewards`.
pub fn add_extra_reward(g: &mut Game, reward: Reward) {
    let run = g.run_mut();
    match &mut run.after_combat {
        Some(AfterCombat::Event { extra_rewards, .. }) => extra_rewards.push(reward),
        _ => run.extra_rewards.push(reward),
    }
}
