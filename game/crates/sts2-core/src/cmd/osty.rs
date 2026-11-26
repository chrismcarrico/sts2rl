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
fn add_pet_internal(g: &mut Game, p: PlayerId, pet: CreatureId) {
    if !g.pc(p).pets.contains(&pet) {
        g.creature_mut(pet).is_pet = true;
        g.creature_mut(pet).pet_owner = Some(p);
        g.pc_mut(p).pets.push(pet);
    }
}

/// `PlayerCmd.AddPet<T>(player)`
pub fn add_pet(cx: &mut Cx, p: PlayerId, monster: MonsterId) -> R<CreatureId> {
    let pet = combat::create_creature(cx.g, monster, CombatSide::Player, None);
    crate::coverage::hit(crate::coverage::Kind::Monster, monster as usize);
    add_pet_internal(cx.g, p, pet);
    creature::add_created(cx, pet)?;
    Ok(pet)
}

/// `OstyCmd.Summon(ctx, summoner, amount, source)`: returns the amount actually summoned.
pub fn summon(cx: &mut Cx, p: PlayerId, amount: Dec, source: Option<ModelRef>) -> R<Dec> {
    // NOTE(port): a turn-start effect can end the fight before Summon Next Turn's own turn-start
    // hook runs. The pets are cleared by then (a living Osty is left among the allies), so a summon
    // into the finished fight would trip the revive assert; it summons nothing instead.
    if !hook::in_progress(cx.g) {
        return Ok(Dec::ZERO);
    }
    let amount = hook::modify_summon_amount(cx.g, amount, source);
    if amount == Dec::ZERO {
        return Ok(Dec::ZERO);
    }
    let existing = cx.combat().allies.iter().copied().find(|&c| cx.creature(c).monster_id() == Some(MonsterId::Osty) && cx.creature(c).pet_owner == Some(p));
    if cx.osty_of(p).is_some_and(|o| cx.is_alive(o)) {
        let osty = cx.osty_of(p).expect("osty");
        creature::gain_max_hp(cx, osty, amount)?;
    } else {
        let is_reviving = existing.is_some();
        let osty = match existing {
            Some(o) => {
                assert!(!cx.is_alive(o), "We shouldn't make it here if Osty is still alive!");
                add_pet_internal(cx.g, p, o);
                o
            }
            None => {
                let o = add_pet(cx, p, MonsterId::Osty)?;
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
    cx.history_add(Some(p.creature()), HistoryKind::Summoned { amount: amount.trunc_i32() });
    hook::after_summon(cx, amount)?;
    Ok(amount)
}
