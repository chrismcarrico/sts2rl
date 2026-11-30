//! Port of `PotionModel`'s use flow, `PotionCmd`, `UsePotionAction` and `DiscardPotionGameAction`.

use crate::api::Action;
use crate::combat;
use crate::dispatch as hook;
use crate::exec::{Cx, LogEvent, R};
use crate::gen::*;
use crate::registry::potion_b;
use crate::state::*;
use crate::types::*;

/// `TargetType.IsSingleTarget()`
pub fn is_single_target(t: TargetType) -> bool {
    matches!(t, TargetType::Self_ | TargetType::AnyEnemy | TargetType::AnyPlayer | TargetType::AnyAlly | TargetType::TargetedNoCreature)
}

/// `PotionModel.IsValidTarget(target)` for a potion of player `owner`.
pub fn is_valid_target(g: &Game, owner: PlayerId, id: PotionId, target: Option<CreatureId>) -> bool {
    let tt = potion_b(id).target_type(g, id);
    match target {
        None => tt == TargetType::TargetedNoCreature || !is_single_target(tt),
        Some(t) => {
            if !g.is_alive(t) {
                return false;
            }
            match tt {
                TargetType::AnyEnemy => g.creature(t).side != CombatSide::Player,
                TargetType::AnyAlly => g.creature(t).is_player && t != owner.creature(),
                TargetType::AnyPlayer => g.creature(t).is_player,
                TargetType::Self_ => t == owner.creature(),
                _ => false,
            }
        }
    }
}

/// Player `owner`'s potion uses and discards available right now (combat play phase).
pub fn legal_potion_actions(g: &Game, owner: PlayerId, out: &mut Vec<Action>) {
    let in_play = g.combat.as_deref().is_some_and(|c| c.in_progress && c.phase == TurnPhase::Play);
    let player = g.player(owner);
    for (slot, p) in player.potions.iter().enumerate() {
        let Some(p) = p else { continue };
        let def = p.id.def();
        let usable = match def.usage {
            PotionUsage::CombatOnly => in_play,
            PotionUsage::AnyTime => in_play || !hook::in_progress(g),
            _ => false,
        };
        // `CanRemovePotions` false (some events) disables both Use and Discard.
        if usable && player.can_remove_potions && potion_b(p.id).passes_custom_usability_check(g, p.uid) {
            match potion_b(p.id).target_type(g, p.id) {
                TargetType::AnyEnemy => {
                    if let Some(c) = g.combat.as_deref() {
                        for &e in &c.enemies {
                            if is_valid_target(g, owner, p.id, Some(e)) && g.is_hittable(e) {
                                out.push(Action::UsePotion { slot: slot as u8, target: Some(e) });
                            }
                        }
                    }
                }
                TargetType::Self_ => {
                    if is_valid_target(g, owner, p.id, Some(owner.creature())) {
                        out.push(Action::UsePotion { slot: slot as u8, target: Some(owner.creature()) });
                    }
                }
                // Any player (in slot order), or any other player.
                TargetType::AnyPlayer | TargetType::AnyAlly => {
                    for t in g.player_creatures() {
                        if is_valid_target(g, owner, p.id, Some(t)) {
                            out.push(Action::UsePotion { slot: slot as u8, target: Some(t) });
                        }
                    }
                }
                _ => out.push(Action::UsePotion { slot: slot as u8, target: None }),
            }
        }
        if player.can_remove_potions {
            out.push(Action::DiscardPotion { slot: slot as u8 });
        }
    }
}

/// `UsePotionAction.ExecuteAction` -> `PotionModel.OnUseWrapper`, then the executor's win check.
pub fn use_potion_action(cx: &mut Cx, owner: PlayerId, slot: u8, target: Option<CreatureId>) -> R {
    let Some(p) = cx.player(owner).potions.get(slot as usize).cloned().flatten() else { return Ok(()) };
    if !is_valid_target(cx.g, owner, p.id, target) {
        return Ok(());
    }
    on_use_wrapper(cx, p.uid, target)?;
    if cx.in_combat() {
        combat::check_win_condition(cx)?;
    }
    Ok(())
}

/// `PotionModel.OnUseWrapper(ctx, target)` for a potion still in the belt.
pub fn on_use_wrapper(cx: &mut Cx, me: PotionRef, target: Option<CreatureId>) -> R {
    let owner = me.owner();
    let Some(slot) = cx.player(owner).potions.iter().position(|p| p.as_ref().is_some_and(|p| p.uid == me)) else { return Ok(()) };
    let p = cx.player(owner).potions[slot].clone().expect("potion");
    // RemoveBeforeUse
    cx.player_mut(owner).potions[slot] = None;
    let in_combat = cx.in_combat();
    hook::before_potion_used(cx, p.uid, p.id, target)?;
    cx.log(LogEvent::PotionUsed { potion: p.id });
    if in_combat {
        combat::begin_card_or_potion_effect(cx.g);
    }
    crate::coverage::hit(crate::coverage::Kind::Potion, p.id as usize);
    // The potion has left the belt: name it directly.
    let entered = cx.cause_push(crate::exec::Cause::Potion { owner, id: p.id });
    let r = potion_b(p.id).on_use(cx, p.uid, p.id, target);
    cx.cause_leave(entered);
    if !matches!(r, Err(crate::exec::Interrupt::Suspend)) && cx.in_combat() {
        combat::end_card_or_potion_effect(cx.g);
    }
    r?;
    if in_combat && hook::in_progress(cx.g) {
        cx.history_add(Some(owner.creature()), HistoryKind::PotionUsed { potion: p.id, target });
    }
    hook::after_potion_used(cx, p.uid, p.id, target)?;
    if cx.in_combat() {
        combat::check_for_empty_hand(cx, owner)?;
    }
    Ok(())
}

/// `PotionCmd.Discard(potion)` by slot.
pub fn discard(cx: &mut Cx, owner: PlayerId, slot: u8) -> R {
    let Some(p) = cx.player(owner).potions.get(slot as usize).cloned().flatten() else { return Ok(()) };
    cx.player_mut(owner).potions[slot as usize] = None;
    hook::after_potion_discarded(cx, p.uid, p.id)
}

/// `PotionCmd.TryToProcure<T>(player)`: returns whether the potion was obtained.
pub fn try_to_procure(cx: &mut Cx, p: PlayerId, id: PotionId) -> R<bool> {
    try_to_procure_at(cx, p, id, None)
}

/// `PotionCmd.TryToProcure(potion, player, slotIndex)`: `None` is the first free slot.
pub fn try_to_procure_at(cx: &mut Cx, p: PlayerId, id: PotionId, slot: Option<usize>) -> R<bool> {
    if !hook::should_procure_potion(cx.g, p, id) {
        return Ok(false);
    }
    let i = match slot {
        Some(i) => {
            if !matches!(cx.player(p).potions.get(i), Some(None)) {
                return Ok(false);
            }
            i
        }
        None => {
            let Some(i) = cx.player(p).potions.iter().position(|s| s.is_none()) else { return Ok(false) };
            i
        }
    };
    let uid = PotionRef::new(p, cx.next_potion_uid);
    cx.next_potion_uid += 1;
    cx.g.note_listener(crate::registry::reg().potion_masks[id as usize]);
    cx.player_mut(p).potions[i] = Some(PotionInst { id, uid, queued: false });
    hook::after_potion_procured(cx, uid)?;
    Ok(true)
}

/// `Player.HasOpenPotionSlots`
pub fn has_open_potion_slots(g: &Game, p: PlayerId) -> bool {
    g.player(p).potions.iter().any(|s| s.is_none())
}

/// Belt potions that can be drunk right now outside combat (`Usage == AnyTime` and the potion's
/// own usability check), as `(slot, id)`. Room screens offer these as `ChoiceItem::Potion` entries
/// after their own options, because the belt stays usable in shops and at rest sites.
pub fn usable_belt_potions(g: &Game, owner: PlayerId) -> Vec<(u8, PotionId)> {
    if hook::in_progress(g) {
        return Vec::new();
    }
    g.player(owner)
        .potions
        .iter()
        .enumerate()
        .filter_map(|(slot, p)| p.as_ref().map(|p| (slot as u8, p)))
        .filter(|(_, p)| p.id.def().usage == PotionUsage::AnyTime && potion_b(p.id).passes_custom_usability_check(g, p.uid))
        .map(|(slot, p)| (slot, p.id))
        .collect()
}

/// Drinks player `owner`'s belt potion in `slot` outside combat (targets the drinker where a target is needed).
pub fn use_belt_potion(cx: &mut Cx, owner: PlayerId, slot: u8) -> R {
    let Some(p) = cx.player(owner).potions.get(slot as usize).cloned().flatten() else { return Ok(()) };
    let target = match potion_b(p.id).target_type(cx.g, p.id) {
        TargetType::Self_ | TargetType::AnyPlayer => Some(owner.creature()),
        _ => None,
    };
    use_potion_action(cx, owner, slot, target)
}
