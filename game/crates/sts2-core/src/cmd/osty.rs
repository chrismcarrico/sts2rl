//! Port of `OstyCmd` and `PlayerCmd.AddPet` (the Necrobinder's pet).

use crate::cmd::{creature, power};
use crate::combat;
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::state::*;
use crate::types::*;

/// `PlayerCombatState.AddPetInternal`
fn add_pet_internal(g: &mut Game, pet: CreatureId) {
    if !g.combat().pcs[0].pets.contains(&pet) {
        g.creature_mut(pet).is_pet = true;
        g.creature_mut(pet).pet_owner = Some(PlayerId::P0);
        g.combat_mut().pcs[0].pets.push(pet);
    }
}

/// `PlayerCmd.AddPet<T>(player)`
pub fn add_pet(cx: &mut Cx, monster: MonsterId) -> R<CreatureId> {
    let pet = combat::create_creature(cx.g, monster, CombatSide::Player, None);
    crate::coverage::hit(crate::coverage::Kind::Monster, monster as usize);
    add_pet_internal(cx.g, pet);
    creature::add_created(cx, pet)?;
    Ok(pet)
}

/// `OstyCmd.Summon(ctx, summoner, amount, source)`: returns the amount actually summoned.
pub fn summon(cx: &mut Cx, amount: Dec, source: Option<ModelRef>) -> R<Dec> {
    let amount = hook::modify_summon_amount(cx.g, amount, source);
    if amount == Dec::ZERO {
        return Ok(Dec::ZERO);
    }
    let existing = cx.combat().allies.iter().copied().find(|&c| cx.creature(c).monster_id() == Some(MonsterId::Osty) && cx.creature(c).is_pet);
    if cx.is_osty_alive() {
        let osty = cx.osty().expect("osty");
        creature::gain_max_hp(cx, osty, amount)?;
    } else {
        let is_reviving = existing.is_some();
        let osty = match existing {
            Some(o) => {
                assert!(!cx.is_alive(o), "We shouldn't make it here if Osty is still alive!");
                add_pet_internal(cx.g, o);
                o
            }
            None => {
                let o = add_pet(cx, MonsterId::Osty)?;
                power::apply(cx, PowerId::DieForYouPower, o, Dec::ONE, None, None)?;
                o
            }
        };
        creature::set_max_hp(cx, osty, amount)?;
        creature::heal(cx, osty, amount)?;
        if is_reviving {
            hook::after_osty_revived(cx, osty)?;
        }
    }
    cx.history_add(Some(CreatureId::PLAYER), HistoryKind::Summoned { amount: amount.trunc_i32() });
    hook::after_summon(cx, amount)?;
    Ok(amount)
}
