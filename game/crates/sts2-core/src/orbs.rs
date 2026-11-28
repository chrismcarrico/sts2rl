//! Port of `OrbQueue` and `OrbCmd`.

use crate::dispatch as hook;
use crate::dotnet::Rng;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::registry::orb_b;
use crate::state::*;

pub const MAX_CAPACITY: i32 = 10;

impl Game {
    pub fn orb(&self, o: OrbRef) -> Option<&OrbInst> {
        self.combat.as_deref()?.pcs.get(o.owner().idx())?.orbs.iter().find(|x| x.uid == o)
    }
    pub fn orb_mut(&mut self, o: OrbRef) -> Option<&mut OrbInst> {
        self.combat.as_deref_mut()?.pcs.get_mut(o.owner().idx())?.orbs.iter_mut().find(|x| x.uid == o)
    }
}

/// The orb an `OrbRef` names during execution: a queued orb, or the one whose loop trigger is
/// running after it left the queue (`Exec::detached_orb`).
impl Cx<'_> {
    pub fn orb(&self, o: OrbRef) -> Option<&OrbInst> {
        self.g.orb(o).or_else(|| self.x.detached_orb.as_ref().filter(|x| x.uid == o))
    }
    pub fn orb_mut(&mut self, o: OrbRef) -> Option<&mut OrbInst> {
        if self.g.orb(o).is_some() {
            self.g.orb_mut(o)
        } else {
            self.x.detached_orb.as_mut().filter(|x| x.uid == o)
        }
    }
}

/// `OrbModel.PassiveVal`
pub fn passive_val(g: &Game, orb: &OrbInst) -> crate::dotnet::Dec {
    orb_b(orb.id).passive_val(g, orb)
}

/// `OrbModel.EvokeVal`
pub fn evoke_val(g: &Game, orb: &OrbInst) -> crate::dotnet::Dec {
    orb_b(orb.id).evoke_val(g, orb)
}

/// `OrbModel.GetRandomOrb(rng)`
pub fn get_random_orb(rng: &mut Rng) -> OrbId {
    const VALID: [OrbId; 5] = [OrbId::LightningOrb, OrbId::FrostOrb, OrbId::DarkOrb, OrbId::PlasmaOrb, OrbId::GlassOrb];
    rng.next_item(&VALID).expect("non-empty")
}

/// `OrbCmd.AddSlots`
pub fn add_slots(cx: &mut Cx, p: PlayerId, amount: i32) -> R {
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    let c = cx.pc_mut(p);
    let amount = (MAX_CAPACITY - c.orb_capacity).min(amount);
    c.orb_capacity += amount;
    Ok(())
}

/// `OrbCmd.RemoveSlots`
pub fn remove_slots(cx: &mut Cx, p: PlayerId, amount: i32) {
    if !hook::is_over_or_ending(cx.g) {
        let c = cx.pc_mut(p);
        let amount = c.orb_capacity.min(amount);
        c.orb_capacity = (c.orb_capacity - amount).max(0);
        while c.orbs.len() as i32 > c.orb_capacity {
            c.orbs.pop();
        }
    }
}

/// `OrbCmd.Channel<T>(ctx, player)`
pub fn channel(cx: &mut Cx, p: PlayerId, id: OrbId) -> R {
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    if cx.player(p).character.def().orb_slots == 0 && cx.pc(p).orb_capacity == 0 {
        add_slots(cx, p, 1)?;
    }
    if cx.pc(p).orbs.len() as i32 >= cx.pc(p).orb_capacity {
        evoke_next(cx, p, true)?;
    }
    // OrbQueue.TryEnqueue
    if cx.pc(p).orb_capacity == 0 {
        return Ok(());
    }
    assert!((cx.pc(p).orbs.len() as i32) < cx.pc(p).orb_capacity, "OrbQueue is full");
    crate::coverage::hit(crate::coverage::Kind::Orb, id as usize);
    cx.g.note_listener(crate::registry::reg().orb_masks[id as usize]);
    let uid = {
        let c = cx.combat_mut();
        let uid = OrbRef::new(p, c.next_orb_uid);
        c.next_orb_uid += 1;
        c.pcs[p.idx()].orbs.push(OrbInst { id, uid, value: orb_b(id).initial_value() });
        uid
    };
    cx.history_add(Some(p.creature()), HistoryKind::OrbChanneled { orb: id });
    cx.log(crate::exec::LogEvent::OrbChanneled { orb: id });
    hook::after_orb_channeled(cx, p, uid)
}

/// `OrbCmd.EvokeNext(ctx, player, dequeue)`
pub fn evoke_next(cx: &mut Cx, p: PlayerId, dequeue: bool) -> R {
    match cx.pc(p).orbs.first().map(|o| o.uid) {
        Some(o) => evoke(cx, o, dequeue),
        None => Ok(()),
    }
}

/// `OrbCmd.EvokeLast(ctx, player, dequeue)`
pub fn evoke_last(cx: &mut Cx, p: PlayerId, dequeue: bool) -> R {
    match cx.pc(p).orbs.last().map(|o| o.uid) {
        Some(o) => evoke(cx, o, dequeue),
        None => Ok(()),
    }
}

fn evoke(cx: &mut Cx, orb: OrbRef, dequeue: bool) -> R {
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    let p = orb.owner();
    if cx.pc(p).orbs.is_empty() {
        return Ok(());
    }
    let Some(inst) = cx.orb(orb).cloned() else { return Ok(()) };
    if dequeue {
        cx.pc_mut(p).orbs.retain(|o| o.uid != orb);
    }
    cx.log(crate::exec::LogEvent::OrbEvoked { orb: inst.id });
    let entered = cx.cause_push(crate::exec::Cause::Orb { owner: p, id: inst.id });
    let targets = orb_b(inst.id).evoke(cx, &inst);
    cx.cause_leave(entered);
    let targets = targets?;
    if cx.creature(p.creature()).in_combat {
        hook::after_orb_evoked(cx, &inst, &targets)?;
    }
    Ok(())
}

/// `OrbCmd.Passive(ctx, orb, target)`
pub fn passive(cx: &mut Cx, orb: OrbRef, target: Option<CreatureId>) -> R {
    if !hook::is_over_or_ending(cx.g) {
        if let Some(id) = cx.orb(orb).map(|o| o.id) {
            let entered = cx.cause_push(crate::exec::Cause::Orb { owner: orb.owner(), id });
            let r = orb_b(id).passive(cx, orb, target);
            cx.cause_leave(entered);
            r?;
        }
    }
    Ok(())
}

fn trigger_all(cx: &mut Cx, p: PlayerId, turn_start: bool) -> R {
    // `Orbs.ToList()`
    let orbs: Vec<OrbInst> = cx.pc(p).orbs.clone();
    trigger_snapshot(cx, &orbs, turn_start)
}

/// The body of `OrbQueue.BeforeTurnEnd` / `AfterTurnStart` over the `Orbs.ToList()` snapshot. An
/// orb that an earlier trigger removed from the queue still gets its own trigger (C# calls it on
/// the object): it is held in `Exec::detached_orb` meanwhile so the behaviour can find it.
#[doc(hidden)]
pub fn trigger_snapshot(cx: &mut Cx, orbs: &[OrbInst], turn_start: bool) -> R {
    for snap in orbs {
        let (orb, id) = (snap.uid, snap.id);
        let owner = orb.owner().creature();
        if !cx.creature(owner).in_combat {
            return Ok(());
        }
        let (count, mods) = hook::modify_orb_passive_trigger_count(cx.g, orb, 1);
        hook::after_modifying_orb_passive_trigger_count(cx, orb, &mods)?;
        if !cx.creature(owner).in_combat {
            return Ok(());
        }
        let mut r = Ok(());
        for _ in 0..count {
            if cx.x.detached_orb.is_none() && cx.g.orb(orb).is_none() {
                cx.x.detached_orb = Some(snap.clone());
            }
            let entered = cx.cause_push(crate::exec::Cause::Orb { owner: orb.owner(), id });
            r = if turn_start { orb_b(id).after_turn_start_orb_trigger(cx, orb) } else { orb_b(id).before_turn_end_orb_trigger(cx, orb) };
            cx.cause_leave(entered);
            if r.is_err() {
                break;
            }
        }
        cx.x.detached_orb = None;
        r?;
    }
    Ok(())
}

/// `OrbQueue.AfterTurnStart`
pub fn after_turn_start(cx: &mut Cx, p: PlayerId) -> R {
    trigger_all(cx, p, true)
}

/// `OrbQueue.BeforeTurnEnd`
pub fn before_turn_end(cx: &mut Cx, p: PlayerId) -> R {
    trigger_all(cx, p, false)
}
