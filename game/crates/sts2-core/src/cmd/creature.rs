//! Port of `MegaCrit.Sts2.Core.Commands.CreatureCmd` and the `Creature.*Internal` mutators.

use crate::cmd::power;
use crate::combat;
use crate::dispatch::{self as hook, CardPreviewMode, DamageHooks, HpLossPhase};
use crate::dotnet::Dec;
use crate::exec::{Cx, LogEvent, R};
use crate::gen::*;
use crate::registry::{monster_b, power_b};
use crate::state::*;
use crate::types::*;

const CAP: i32 = 999_999_999;

// ---- Creature internals

/// `Creature.DamageBlockInternal`
fn damage_block_internal(g: &mut Game, c: CreatureId, amount: Dec, props: ValueProp) -> Dec {
    let cr = g.creature_mut(c);
    let blocked = if props.contains(ValueProp::UNBLOCKABLE) { Dec::ZERO } else { Dec::from_i32(cr.block).min(amount) };
    cr.block -= blocked.trunc_i32();
    blocked
}

/// `Creature.LoseHpInternal`
pub fn lose_hp_internal(g: &mut Game, c: CreatureId, amount: Dec, props: ValueProp) -> DamageResult {
    let cr = g.creature_mut(c);
    let killed = cr.hp > 0 && amount >= Dec::from_i32(cr.hp);
    let before = cr.hp;
    let num = amount.min(Dec::from_i32(CAP)).trunc_i32();
    cr.hp = (cr.hp - num).max(0);
    DamageResult {
        receiver: c,
        props,
        blocked_damage: 0,
        unblocked_damage: before - cr.hp,
        overkill_damage: if killed { (num - before).max(0) } else { 0 },
        was_block_broken: false,
        was_fully_blocked: false,
        was_target_killed: killed,
    }
}

fn empty_result(c: CreatureId, props: ValueProp) -> DamageResult {
    DamageResult {
        receiver: c,
        props,
        blocked_damage: 0,
        unblocked_damage: 0,
        overkill_damage: 0,
        was_block_broken: false,
        was_fully_blocked: false,
        was_target_killed: false,
    }
}

/// `Creature.GainBlockInternal`
pub fn gain_block_internal(g: &mut Game, c: CreatureId, amount: Dec) {
    let cr = g.creature_mut(c);
    cr.block = (Dec::from_i32(cr.block) + amount).min(Dec::from_i32(CAP)).trunc_i32();
}

/// `Creature.LoseBlockInternal`
pub fn lose_block_internal(g: &mut Game, c: CreatureId, amount: Dec) {
    let cr = g.creature_mut(c);
    cr.block = (Dec::from_i32(cr.block) - amount).max(Dec::ZERO).trunc_i32();
}

/// `Creature.SetCurrentHpInternal`
pub fn set_current_hp_internal(g: &mut Game, c: CreatureId, amount: Dec) {
    let cr = g.creature_mut(c);
    cr.hp = amount.min(Dec::from_i32(cr.max_hp)).trunc_i32();
}

/// `Creature.HealInternal`
pub fn heal_internal(g: &mut Game, c: CreatureId, amount: Dec) {
    let was_dead = g.is_dead(c);
    let hp = g.creature(c).hp;
    set_current_hp_internal(g, c, Dec::from_i32(hp) + amount);
    if was_dead && !g.is_dead(c) {
        if let Some(p) = g.creature(c).player {
            g.player_mut(p).active_for_hooks = true;
        }
    }
}

/// `Creature.SetMaxHpInternal`
pub fn set_max_hp_internal(g: &mut Game, c: CreatureId, amount: Dec) {
    let cr = g.creature_mut(c);
    cr.max_hp = amount.trunc_i32().min(CAP);
    cr.hp = cr.hp.min(cr.max_hp);
}

// ---- commands

/// `CreatureCmd.Damage(ctx, targets, amount, props, dealer, cardSource)`
pub fn damage(cx: &mut Cx, targets: &[CreatureId], amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R<Vec<DamageResult>> {
    if let Some(d) = dealer {
        if cx.is_dead(d) {
            return Ok(targets.iter().map(|&t| empty_result(t, props)).collect());
        }
    }
    let mut results: Vec<DamageResult> = Vec::new();
    if targets.is_empty() {
        return Ok(results);
    }
    let in_combat = cx.in_combat();
    for &original in targets {
        if cx.is_dead(original) {
            continue;
        }
        let (modified, mods) = hook::modify_damage(cx.g, Some(original), dealer, amount, props, card_source, DamageHooks::ALL, CardPreviewMode::None);
        let damage_mods = if cx.x.log_enabled { mods.clone() } else { Default::default() };
        hook::after_modifying_damage_amount(cx, card_source, &mods)?;
        hook::before_damage_received(cx, original, modified, props, dealer, card_source)?;
        // A pet's hits are absorbed by its owner's block.
        let block_owner = cx.pet_owner_creature(original).unwrap_or(original);
        let blocked = damage_block_internal(cx.g, block_owner, modified, props);
        let (mut unblocked, mods) = hook::modify_hp_lost(cx.g, original, (modified - blocked).max(Dec::ZERO), props, dealer, card_source, HpLossPhase::BeforeOsty);
        hook::after_modifying_hp_lost_before_osty(cx, &mods)?;
        let unblocked_target = if in_combat { hook::modify_unblocked_damage_target(cx.g, original, unblocked, props, dealer) } else { original };
        let (v, mods) = hook::modify_hp_lost(cx.g, unblocked_target, unblocked, props, dealer, card_source, HpLossPhase::AfterOsty);
        unblocked = v;
        hook::after_modifying_hp_lost_after_osty(cx, &mods)?;
        let mut main = lose_hp_internal(cx.g, unblocked_target, unblocked, props);
        let was_block_broken = cx.creature(original).block <= 0 && blocked > Dec::ZERO;
        let was_fully_blocked =
            !props.contains(ValueProp::UNBLOCKABLE) && (blocked > Dec::ZERO || cx.creature(original).block > 0) && unblocked.trunc_i32() == 0;
        let mut batch: Vec<DamageResult> = Vec::with_capacity(2);
        if original == unblocked_target {
            main.blocked_damage = blocked.trunc_i32();
            main.was_block_broken = was_block_broken;
            main.was_fully_blocked = was_fully_blocked;
            batch.push(main);
        } else {
            batch.push(main);
            let (spill, mods) =
                hook::modify_hp_lost(cx.g, original, Dec::from_i32(main.overkill_damage), props, dealer, card_source, HpLossPhase::AfterOsty);
            hook::after_modifying_hp_lost_after_osty(cx, &mods)?;
            let mut r = if spill > Dec::ZERO { lose_hp_internal(cx.g, original, spill, props) } else { empty_result(original, props) };
            r.blocked_damage = blocked.trunc_i32();
            r.was_block_broken = was_block_broken;
            r.was_fully_blocked = was_fully_blocked;
            batch.push(r);
        }
        for item in &batch {
            if hook::in_progress(cx.g) && !hook::is_ending(cx.g) {
                // `DamageReceivedEntry.Actor` is the receiver.
                cx.history_add(Some(item.receiver), HistoryKind::DamageReceived { result: *item, dealer, card: card_source });
            }
            cx.log_with(
                LogEvent::Damage { target: item.receiver, blocked: item.blocked_damage, unblocked: item.unblocked_damage, killed: item.was_target_killed, dealer },
                &damage_mods,
                card_source.map(ModelRef::Card),
            );
        }
        results.extend(batch);
    }
    let mut killed: Vec<CreatureId> = Vec::new();
    for r in &results {
        let target = r.receiver;
        if r.was_block_broken {
            hook::after_block_broken(cx, target)?;
        }
        if r.unblocked_damage > 0 {
            hook::after_current_hp_changed(cx, target, Dec::from_i32(-r.unblocked_damage))?;
        }
        if in_combat {
            hook::after_damage_given(cx, dealer, r, props, target, card_source)?;
        }
        if !r.was_target_killed || !cx.is_dead(target) {
            hook::after_damage_received(cx, target, r, props, dealer, card_source)?;
        } else {
            killed.push(target);
        }
    }
    kill_all(cx, &killed, false)?;
    Ok(results)
}

/// `CreatureCmd.Damage` with a single target.
pub fn damage_one(cx: &mut Cx, target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R<Vec<DamageResult>> {
    damage(cx, &[target], amount, props, dealer, card_source)
}

/// `CreatureCmd.Kill(creature, force)`
pub fn kill(cx: &mut Cx, creature: CreatureId, force: bool) -> R {
    kill_all(cx, &[creature], force)
}

/// `CreatureCmd.Kill(creatures, force)`
pub fn kill_all(cx: &mut Cx, creatures: &[CreatureId], force: bool) -> R {
    if creatures.is_empty() {
        return Ok(());
    }
    let has_player = creatures.iter().any(|&c| cx.creature(c).is_player);
    for &c in creatures {
        kill_without_checking_win_condition(cx, c, force, 0)?;
    }
    // The fight (and the run) is lost once every player is dead.
    if has_player && combat::all_players_dead(cx.g) {
        if hook::in_progress(cx.g) {
            combat::lose_combat(cx.g);
        }
        cx.g.lost = true;
    }
    Ok(())
}

fn kill_without_checking_win_condition(cx: &mut Cx, creature: CreatureId, force: bool, recursion: u32) -> R {
    let (in_combat, is_player) = {
        let cr = cx.creature(creature);
        (cr.in_combat, cr.is_player)
    };
    if !in_combat && !is_player {
        return Ok(());
    }
    let hp = cx.creature(creature).hp;
    if hp > 0 {
        lose_hp_internal(cx.g, creature, Dec::from_i32(hp), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED);
        hook::after_current_hp_changed(cx, creature, Dec::from_i32(-hp))?;
    }
    hook::before_death(cx, creature)?;
    let verdict = if force || cx.creature(creature).max_hp <= 0 { Ok(()) } else { hook::should_die(cx.g, creature) };
    match verdict {
        Ok(()) => {
            cx.log(LogEvent::CreatureDied { creature });
            // `Died` event: PlayerCombatState.OnPetDied
            if let Some(owner) = cx.creature(creature).pet_owner.filter(|_| in_combat) {
                if hook::should_creature_be_removed_from_combat_after_death(cx.g, creature) {
                    cx.pc_mut(owner).pets.retain(|p| *p != creature);
                }
            }
            let should_remove = in_combat && hook::should_creature_be_removed_from_combat_after_death(cx.g, creature);
            hook::after_death(cx, creature, false)?;
            let teammates: Vec<CreatureId> =
                if in_combat { cx.teammates_of(creature).into_iter().filter(|&t| cx.is_alive(t)).collect() } else { Vec::new() };
            let side = cx.creature(creature).side;
            if should_remove && side == CombatSide::Enemy && cx.combat().enemies.contains(&creature) {
                combat::manager_remove_creature(cx.g, creature);
                if !cx.monster(creature).is_performing_move {
                    combat::state_remove_creature(cx.g, creature, true);
                }
            }
            let is_primary = hook::is_primary_enemy(cx.g, creature);
            let removed = remove_all_powers_after_death(cx, creature);
            for p in removed {
                let id = cx.power(p).id;
                power_b(id).after_removed(cx, p, creature)?;
            }
            if side == CombatSide::Enemy {
                if is_primary && !teammates.is_empty() && teammates.iter().all(|&t| hook::is_secondary_enemy(cx.g, t)) {
                    kill_all(cx, &teammates, false)?;
                }
            } else if let Some(p) = cx.creature(creature).player {
                if let Some(c) = cx.combat.as_deref_mut() {
                    c.pcs[p.idx()].orbs.clear();
                    c.pcs[p.idx()].orb_capacity = 0;
                }
                if let Some(osty) = cx.osty_of(p) {
                    if cx.is_alive(osty) {
                        kill(cx, osty, force)?;
                    }
                }
                cx.player_mut(p).active_for_hooks = false;
            }
        }
        Err(preventer) => {
            assert!(recursion < 10, "something is continually preventing the last creature from being killed");
            hook::after_death(cx, creature, true)?;
            hook::after_preventing_death(cx, preventer, creature)?;
            if cx.is_dead(creature) {
                kill_without_checking_win_condition(cx, creature, force, recursion + 1)?;
            }
        }
    }
    Ok(())
}

/// `Creature.RemoveAllPowersInternalExcept(except)`: returns the removed powers.
pub fn remove_all_powers_except(cx: &mut Cx, creature: CreatureId, except: &[PowerRef]) -> Vec<PowerRef> {
    let list: Vec<PowerRef> = cx.powers_of(creature).filter(|p| !except.contains(p)).collect();
    for &p in &list {
        power::remove_internal(cx, p);
    }
    list
}

/// `Creature.RemoveAllPowersAfterDeath`
fn remove_all_powers_after_death(cx: &mut Cx, creature: CreatureId) -> Vec<PowerRef> {
    let keep: Vec<PowerRef> = cx
        .powers_of(creature)
        .filter(|&p| {
            let id = cx.power(p).id;
            !power_b(id).should_power_be_removed_after_owner_death(cx.g, p) || !hook::should_power_be_removed_on_death(cx.g, p)
        })
        .collect();
    remove_all_powers_except(cx, creature, &keep)
}

/// `CreatureCmd.Escape`
pub fn escape(cx: &mut Cx, creature: CreatureId) -> R {
    if cx.is_dead(creature) || !cx.creature(creature).in_combat {
        return Ok(());
    }
    remove_all_powers_except(cx, creature, &[]);
    combat::manager_remove_creature(cx.g, creature);
    cx.combat_mut().escaped.push(creature);
    combat::state_remove_creature(cx.g, creature, true);
    Ok(())
}

/// `CreatureCmd.GainBlock(creature, amount, props, cardPlay)`: returns the amount gained.
pub fn gain_block(cx: &mut Cx, creature: CreatureId, amount: Dec, props: ValueProp, play: Option<&CardPlay>) -> R<Dec> {
    if hook::is_over_or_ending(cx.g) {
        return Ok(Dec::ZERO);
    }
    let card = play.map(|p| p.card);
    hook::before_block_gained(cx, creature, amount, props, card)?;
    let (v, mods) = hook::modify_block(cx.g, creature, amount, props, card, play);
    let modified = v.max(Dec::ZERO);
    hook::after_modifying_block_amount(cx, modified, card, play, &mods)?;
    if modified > Dec::ZERO {
        gain_block_internal(cx.g, creature, modified);
        cx.history_add(Some(creature), HistoryKind::BlockGained { receiver: creature, amount: modified.trunc_i32(), props, card, play: play.map(|p| p.serial) });
        cx.log_with(LogEvent::BlockGained { target: creature, amount: modified.trunc_i32() }, &mods, card.map(ModelRef::Card));
    }
    hook::after_block_gained(cx, creature, modified, props, card)?;
    Ok(modified)
}

/// `CreatureCmd.GainBlock(creature, blockVar, cardPlay)` for a card's `Block` var.
pub fn gain_block_var(cx: &mut Cx, creature: CreatureId, card: CardUid, key: Var, play: Option<&CardPlay>) -> R<Dec> {
    let (amount, props) = {
        let c = cx.card(card);
        (c.var(key), c.var_def(key).props)
    };
    gain_block(cx, creature, amount, props, play)
}

/// `CreatureCmd.LoseBlock`
pub fn lose_block(cx: &mut Cx, creature: CreatureId, amount: Dec) -> R {
    if !hook::is_over_or_ending(cx.g) && !cx.is_dead(creature) && amount > Dec::ZERO {
        let before = cx.creature(creature).block;
        lose_block_internal(cx.g, creature, amount);
        if before > 0 && cx.creature(creature).block <= 0 {
            hook::after_block_broken(cx, creature)?;
        }
    }
    Ok(())
}

/// `CreatureCmd.Heal`
pub fn heal(cx: &mut Cx, creature: CreatureId, amount: Dec) -> R {
    if hook::is_ending(cx.g) && !cx.creature(creature).is_player {
        return Ok(());
    }
    let before = cx.creature(creature).hp;
    heal_internal(cx.g, creature, amount);
    let healed = cx.creature(creature).hp - before;
    if healed != 0 {
        cx.log(LogEvent::Healed { target: creature, amount: healed });
    }
    if amount > Dec::ZERO && cx.creature(creature).in_combat {
        hook::after_current_hp_changed(cx, creature, amount)?;
    }
    Ok(())
}

/// `CreatureCmd.SetCurrentHp`
pub fn set_current_hp(cx: &mut Cx, creature: CreatureId, amount: Dec) -> R {
    let before = Dec::from_i32(cx.creature(creature).hp);
    set_current_hp_internal(cx.g, creature, amount);
    if amount != before {
        hook::after_current_hp_changed(cx, creature, amount - before)?;
    }
    if cx.is_dead(creature) {
        kill(cx, creature, false)?;
    }
    Ok(())
}

/// `CreatureCmd.SetMaxHp`: returns the change in max HP.
pub fn set_max_hp(cx: &mut Cx, creature: CreatureId, amount: Dec) -> R<Dec> {
    let old = cx.creature(creature).max_hp;
    set_max_hp_internal(cx.g, creature, amount.max(Dec::ZERO));
    let new = cx.creature(creature).max_hp;
    if new != old {
        cx.log(LogEvent::MaxHpChanged { target: creature, delta: new - old });
    }
    if new <= 0 {
        kill(cx, creature, false)?;
    }
    Ok(Dec::from_i32(new - old))
}

/// `CreatureCmd.GainMaxHp`
pub fn gain_max_hp(cx: &mut Cx, creature: CreatureId, amount: Dec) -> R {
    assert!(amount >= Dec::ZERO, "amount must be non-negative. Use LoseMaxHp for max HP loss.");
    let max = Dec::from_i32(cx.creature(creature).max_hp);
    let gained = set_max_hp(cx, creature, max + amount)?;
    heal(cx, creature, gained)
}

/// `CreatureCmd.LoseMaxHp`
pub fn lose_max_hp(cx: &mut Cx, creature: CreatureId, amount: Dec, is_from_card: bool) -> R {
    assert!(amount >= Dec::ZERO, "amount must be non-negative. Use GainMaxHp for max HP gain.");
    let new_max = Dec::from_i32(cx.creature(creature).max_hp) - amount;
    let hp = Dec::from_i32(cx.creature(creature).hp);
    if new_max < hp {
        let mut props = ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED;
        if is_from_card {
            props |= ValueProp::MOVE;
        }
        damage_one(cx, creature, hp - new_max, props, None, None)?;
    }
    set_max_hp(cx, creature, new_max.max(Dec::ONE))?;
    Ok(())
}

/// `CreatureCmd.SetMaxAndCurrentHp`
pub fn set_max_and_current_hp(cx: &mut Cx, creature: CreatureId, amount: Dec) -> R {
    set_max_hp(cx, creature, amount)?;
    set_current_hp(cx, creature, amount)
}

/// `CreatureCmd.Add<T>(combatState, slotName)`: summons an enemy mid-combat.
pub fn add(cx: &mut Cx, monster: MonsterId, slot: Option<&str>) -> R<CreatureId> {
    add_on_side(cx, monster, CombatSide::Enemy, slot)
}

/// `CreatureCmd.Add(monster, combatState, side, slotName)`
pub fn add_on_side(cx: &mut Cx, monster: MonsterId, side: CombatSide, slot: Option<&str>) -> R<CreatureId> {
    assert!(hook::in_progress(cx.g), "Attempted to add a creature outside of combat.");
    let c = combat::create_creature(cx.g, monster, side, slot);
    add_created(cx, c)?;
    Ok(c)
}

/// `CreatureCmd.Add(creature)`
pub fn add_created(cx: &mut Cx, creature: CreatureId) -> R {
    combat::state_add_creature(cx.g, creature);
    combat::manager_add_creature(cx.g, creature);
    let monster = cx.creature(creature).monster_id();
    cx.log(LogEvent::CreatureAdded { creature, monster });
    combat::after_creature_added(cx, creature)?;
    hook::after_creature_added_to_combat(cx, creature)
}

/// `CreatureCmd.Stun(creature, nextMoveId)`: the default stun (no-op move).
pub fn stun(cx: &mut Cx, creature: CreatureId, next_move: Option<&str>) -> R {
    crate::monster::stun_internal(cx.g, creature, next_move);
    Ok(())
}

/// Convenience for `MonsterModel.AfterAddedToRoom` overrides.
pub fn monster_after_added_to_room(cx: &mut Cx, creature: CreatureId) -> R {
    let id = cx.monster(creature).id;
    monster_b(id).after_added_to_room(cx, creature)
}
