//! Port of `MegaCrit.Sts2.Core.Commands.PlayerCmd` (energy, stars, gold).

use crate::combat;
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, LogEvent, R};
use crate::state::*;

/// `PlayerCmd.EndTurn(player, canBackOut: false)`: the turn ends after the current action.
pub fn end_turn(cx: &mut Cx) {
    if let Some(c) = cx.combat.as_deref_mut() {
        c.pcs[0].ready_to_end_turn = true;
    }
}

/// `PlayerCmd.GainEnergy`
pub fn gain_energy(cx: &mut Cx, amount: Dec) -> R {
    if amount > Dec::ZERO && !hook::is_ending(cx.g) {
        let (v, mods) = hook::modify_energy_gain(cx.g, amount);
        hook::after_modifying_energy_gain(cx, &mods)?;
        if v > Dec::ZERO {
            combat::gain_energy(cx, v);
        }
    }
    Ok(())
}

/// `PlayerCmd.LoseEnergy`
pub fn lose_energy(cx: &mut Cx, amount: Dec) -> R {
    if amount <= Dec::ZERO || hook::is_ending(cx.g) {
        return Ok(());
    }
    combat::lose_energy(cx, amount);
    Ok(())
}

/// `PlayerCmd.SetEnergy`
pub fn set_energy(cx: &mut Cx, amount: Dec) -> R {
    if !hook::is_ending(cx.g) {
        let energy = Dec::from_i32(cx.combat().pcs[0].energy);
        if energy < amount {
            gain_energy(cx, amount - energy)?;
        } else if energy > amount {
            lose_energy(cx, energy - amount)?;
        }
    }
    Ok(())
}

/// `PlayerCmd.GainStars`
pub fn gain_stars(cx: &mut Cx, amount: Dec) -> R {
    if !hook::is_ending(cx.g) && hook::should_gain_stars(cx.g, amount) {
        combat::gain_stars(cx, amount);
        hook::after_stars_gained(cx, amount.trunc_i32())?;
    }
    Ok(())
}

/// `PlayerCmd.LoseStars`
pub fn lose_stars(cx: &mut Cx, amount: Dec) -> R {
    if hook::is_ending(cx.g) {
        return Ok(());
    }
    combat::lose_stars(cx, amount);
    Ok(())
}

/// `PlayerCmd.SetStars`
pub fn set_stars(cx: &mut Cx, amount: Dec) -> R {
    if !hook::is_ending(cx.g) {
        let stars = Dec::from_i32(cx.combat().pcs[0].stars);
        if stars < amount {
            gain_stars(cx, amount - stars)?;
        } else if stars > amount {
            lose_stars(cx, stars - amount)?;
        }
    }
    Ok(())
}

/// `PlayerCmd.GainGold`
pub fn gain_gold(cx: &mut Cx, amount: Dec) -> R {
    let (amount, mods) = hook::modify_gold_gained(cx.g, amount);
    hook::after_modifying_gold_gained(cx, &mods, amount)?;
    if !(amount > Dec::ZERO) {
        return Ok(());
    }
    cx.players[0].gold += amount.trunc_i32();
    cx.log(LogEvent::GoldChanged { delta: amount.trunc_i32() });
    hook::after_gold_gained(cx)
}

/// `PlayerCmd.LoseGold`
pub fn lose_gold(cx: &mut Cx, amount: Dec) -> R {
    let before = cx.players[0].gold;
    cx.players[0].gold = (cx.players[0].gold - amount.trunc_i32()).max(0);
    let delta = cx.players[0].gold - before;
    cx.log(LogEvent::GoldChanged { delta });
    Ok(())
}

/// `PlayerCmd.SetGold`
pub fn set_gold(cx: &mut Cx, amount: Dec) -> R {
    let gold = Dec::from_i32(cx.players[0].gold);
    if gold < amount {
        gain_gold(cx, amount - gold)?;
    } else if gold > amount {
        lose_gold(cx, gold - amount)?;
    }
    Ok(())
}

/// `Player.SetMaxPotionCountInternal`
fn set_max_potion_count(g: &mut Game, new_max: usize) {
    let slots = &mut g.players[0].potions;
    if new_max > slots.len() {
        slots.resize(new_max, None);
    } else if new_max < slots.len() {
        let mut i = slots.len();
        while i > new_max {
            i -= 1;
            if slots[i].is_some() {
                if let Some(free) = slots.iter().position(|s| s.is_none()) {
                    if free < new_max {
                        slots[free] = slots[i].take();
                    }
                }
            }
            slots.remove(i);
        }
    }
}

/// `PlayerCmd.GainMaxPotionCount`
pub fn gain_max_potion_count(g: &mut Game, amount: i32) {
    let n = g.players[0].potions.len() as i32 + amount;
    set_max_potion_count(g, n.max(0) as usize);
}

/// `PlayerCmd.LoseMaxPotionCount`
pub fn lose_max_potion_count(g: &mut Game, amount: i32) {
    let n = g.players[0].potions.len() as i32 - amount;
    set_max_potion_count(g, n.max(0) as usize);
}
