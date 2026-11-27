//! Port of `MegaCrit.Sts2.Core.Commands.PowerCmd`.

use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, LogEvent, R};
use crate::gen::*;
use crate::registry::power_b;
use crate::state::*;
use crate::types::*;

/// `powerModel.ToMutable()` for `target`: allocates an unattached instance.
pub fn new_instance(g: &mut Game, id: PowerId, target: CreatureId) -> PowerRef {
    crate::coverage::hit(crate::coverage::Kind::Power, id as usize);
    g.note_listener(crate::registry::reg().power_masks[id as usize]);
    let c = g.combat_mut();
    let uid = PowerUid(c.powers.len() as u32);
    c.powers.push(PowerInst {
        id,
        uid,
        owner: target,
        amount: 0,
        amount_on_turn_start: 0,
        skip_next_duration_tick: false,
        applier: None,
        target: None,
        attached: false,
        data: [0; 4],
        dec: Dec::ZERO,
        card: None,
        cards: Vec::new(),
    });
    PowerRef { owner: target, uid }
}

/// `PowerModel.SetAmount`
pub fn set_amount(cx: &mut Cx, p: PowerRef, amount: i32) {
    let amount = amount.clamp(-999_999_999, 999_999_999);
    let inst = cx.power_mut(p);
    let change = amount - inst.amount;
    if change != 0 {
        inst.amount = amount;
        let id = inst.id;
        cx.log(LogEvent::PowerChanged { target: p.owner, power: id, amount: change, total: amount });
    }
}

/// `PowerModel.ShouldRemoveDueToAmount`
pub fn should_remove_due_to_amount(g: &Game, p: PowerRef) -> bool {
    let inst = g.power(p);
    if inst.id.def().allow_negative {
        inst.amount == 0
    } else {
        inst.amount <= 0
    }
}

/// `PowerCmd.FindExistingInstanceForStacking`
pub fn find_existing_instance_for_stacking(g: &Game, id: PowerId, target: CreatureId, applier: Option<CreatureId>) -> Option<PowerRef> {
    match id.def().instance {
        PowerInstanceType::Instanced => None,
        PowerInstanceType::InstancedPerApplier => g.get_power_instances(target, id).into_iter().find(|p| g.power(*p).applier == applier),
        PowerInstanceType::None => g.get_power(target, id),
    }
}

/// `PowerCmd.Apply<T>(ctx, target, amount, applier, cardSource)`
pub fn apply(cx: &mut Cx, id: PowerId, target: CreatureId, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R<Option<PowerRef>> {
    if hook::is_ending(cx.g) {
        return Ok(None);
    }
    if !cx.can_receive_powers(target) {
        return Ok(None);
    }
    // MP-APPROX: the multiplayer scaling is applied to powers that enemies receive (the call site
    // in `PowerCmd.Apply` is not preserved).
    let amount = if cx.is_multiplayer() && cx.creature(target).side == CombatSide::Enemy {
        crate::registry::power_b(id).scaled_amount_for_multiplayer(cx.g, applier, amount, target, card_source)
    } else {
        amount
    };
    match find_existing_instance_for_stacking(cx.g, id, target, applier) {
        None => {
            let p = new_instance(cx.g, id, target);
            apply_instance(cx, p, target, amount, applier, card_source)?;
            Ok(Some(p))
        }
        Some(p) => {
            if modify_amount(cx, p, amount, applier, card_source)? == 0 {
                Ok(None)
            } else {
                Ok(Some(p))
            }
        }
    }
}

/// `PowerCmd.Apply<T>(ctx, IEnumerable<Creature> targets, ...)`
pub fn apply_all(cx: &mut Cx, id: PowerId, targets: &[CreatureId], amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R<Vec<PowerRef>> {
    let mut out = Vec::new();
    for &t in targets {
        if let Some(p) = apply(cx, id, t, amount, applier, card_source)? {
            out.push(p);
        }
    }
    Ok(out)
}

/// `PowerCmd.Apply(ctx, PowerModel power, target, amount, applier, cardSource)`
pub fn apply_instance(cx: &mut Cx, power: PowerRef, target: CreatureId, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    if hook::is_ending(cx.g) || amount == Dec::ZERO || !cx.can_receive_powers(target) {
        return Ok(());
    }
    let id = cx.power(power).id;
    if let Some(existing) = find_existing_instance_for_stacking(cx.g, id, target, applier) {
        modify_amount(cx, existing, amount, applier, card_source)?;
        return Ok(());
    }
    cx.power_mut(power).applier = applier;
    hook::before_power_amount_changed(cx, power, amount, target, applier, card_source)?;
    let mut modified = amount;
    let mut given_mods = None;
    if let Some(a) = applier {
        if cx.contains_creature(a) {
            let (v, m) = hook::modify_power_amount_given(cx.g, id, a, modified, Some(target), card_source);
            modified = v;
            given_mods = Some(m);
        }
    }
    let (v, received_mods) = hook::modify_power_amount_received(cx.g, id, target, modified, applier);
    modified = v;
    power_b(id).before_applied(cx, power, target, modified, applier, card_source)?;
    if cx.can_receive_powers(target) {
        // PowerModel.ApplyInternal
        if modified != Dec::ZERO {
            set_amount(cx, power, modified.trunc_i32());
            cx.power_mut(power).attached = true;
            cx.creature_mut(target).powers.push(power.uid);
            cx.history_add(Some(target), HistoryKind::PowerReceived { power: id, power_uid: power.uid, owner: target, amount: modified, applier });
        }
        let ty = power_b(id).power_type(cx.g, power);
        if cx.creature(target).side == CombatSide::Player && ty == PowerType::Debuff {
            cx.power_mut(power).skip_next_duration_tick = true;
        }
        if let Some(m) = &given_mods {
            hook::after_modifying_power_amount_given(cx, m, power)?;
        }
        hook::after_modifying_power_amount_received(cx, &received_mods, power)?;
        if modified != Dec::ZERO {
            power_b(id).after_applied(cx, power, applier, card_source)?;
            hook::after_power_amount_changed(cx, power, modified, applier, card_source)?;
        }
    }
    Ok(())
}

/// `PowerCmd.Decrement`
pub fn decrement(cx: &mut Cx, power: PowerRef) -> R {
    modify_amount(cx, power, Dec::from_i32(-1), None, None)?;
    Ok(())
}

/// `PowerCmd.TickDownDuration`
pub fn tick_down_duration(cx: &mut Cx, power: PowerRef) -> R {
    if cx.power(power).skip_next_duration_tick {
        cx.power_mut(power).skip_next_duration_tick = false;
        Ok(())
    } else {
        decrement(cx, power)
    }
}

/// `PowerCmd.ModifyAmount`: returns the power's new amount.
pub fn modify_amount(cx: &mut Cx, power: PowerRef, offset: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R<i32> {
    if hook::is_ending(cx.g) {
        return Ok(0);
    }
    let owner = power.owner;
    if !cx.creature(owner).in_combat {
        return Ok(0);
    }
    let id = cx.power(power).id;
    hook::before_power_amount_changed(cx, power, offset, owner, applier, card_source)?;
    let mut modified = offset;
    let mut mods = None;
    if let Some(a) = applier {
        if cx.contains_creature(a) {
            let (v, m) = hook::modify_power_amount_given(cx.g, id, a, modified, Some(owner), card_source);
            modified = v;
            mods = Some(m);
        }
    }
    let (v, received_mods) = hook::modify_power_amount_received(cx.g, id, owner, modified, applier);
    modified = v;
    cx.history_add(Some(owner), HistoryKind::PowerReceived { power: id, power_uid: power.uid, owner, amount: modified, applier });
    let new_amount = cx.power(power).amount + modified.trunc_i32();
    set_amount(cx, power, new_amount);
    if let Some(m) = &mods {
        hook::after_modifying_power_amount_given(cx, m, power)?;
    }
    hook::after_modifying_power_amount_received(cx, &received_mods, power)?;
    if modified.trunc_i32() != 0 {
        hook::after_power_amount_changed(cx, power, modified, applier, card_source)?;
    }
    if should_remove_due_to_amount(cx.g, power) {
        remove(cx, power)?;
    }
    Ok(new_amount)
}

/// `PowerModel.RemoveInternal`: detaches from the owner's list. The instance stays addressable.
pub fn remove_internal(cx: &mut Cx, power: PowerRef) {
    let uid = power.uid;
    let cr = cx.creature_mut(power.owner);
    if let Some(i) = cr.powers.iter().position(|u| *u == uid) {
        cr.powers.remove(i);
    }
    let inst = cx.power_mut(power);
    if inst.attached {
        inst.attached = false;
        let id = inst.id;
        cx.log(LogEvent::PowerRemoved { target: power.owner, power: id });
    }
}

/// `PowerCmd.Remove(power)`
pub fn remove(cx: &mut Cx, power: PowerRef) -> R {
    remove_internal(cx, power);
    let id = cx.power(power).id;
    power_b(id).after_removed(cx, power, power.owner)
}

/// `PowerCmd.Remove<T>(creature)`
pub fn remove_by_id(cx: &mut Cx, creature: CreatureId, id: PowerId) -> R {
    if let Some(p) = cx.get_power(creature, id) {
        remove(cx, p)?;
    }
    Ok(())
}

/// `PowerCmd.Apply<T>(ctx, Owner.Creature, amount, Owner.Creature, this)` in a card: the card's owner
/// applies the power to themselves, with the card as its source.
pub fn apply_self(cx: &mut Cx, card: CardUid, id: PowerId, amount: Dec) -> R<Option<PowerRef>> {
    let p = cx.card(card).owner.creature();
    apply(cx, id, p, amount, Some(p), Some(card))
}

/// `PowerModel.GetTypeForAmount(amount)` for a canonical power (no instance).
pub fn type_for_amount_of(id: PowerId, base: PowerType, amount: Dec) -> PowerType {
    let def = id.def();
    if def.stack == PowerStackType::Counter && def.allow_negative && amount < Dec::ZERO {
        return PowerType::Debuff;
    }
    if !def.allow_negative && base == PowerType::Debuff && amount < Dec::ZERO {
        return PowerType::Buff;
    }
    base
}

/// `power.GetTypeForAmount(amount)`
pub fn type_for_amount(g: &Game, p: PowerRef, amount: Dec) -> PowerType {
    let id = g.power(p).id;
    type_for_amount_of(id, crate::registry::power_b(id).power_type(g, p), amount)
}

/// `power.TypeForCurrentAmount`
pub fn type_for_current_amount(g: &Game, p: PowerRef) -> PowerType {
    type_for_amount(g, p, Dec::from_i32(g.power(p).amount))
}
