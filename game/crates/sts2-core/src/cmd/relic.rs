//! Port of `RelicCmd`.

use crate::exec::{Cx, LogEvent, R};
use crate::gen::*;
use crate::registry::relic_b;
use crate::state::*;

/// `RelicCmd.Obtain<T>(player)`
pub fn obtain(cx: &mut Cx, p: PlayerId, id: RelicId) -> R<RelicRef> {
    obtain_at(cx, p, id, None)
}

/// `RelicCmd.Obtain(relic, player, index)`
pub fn obtain_at(cx: &mut Cx, p: PlayerId, id: RelicId, index: Option<usize>) -> R<RelicRef> {
    obtain_configured(cx, p, id, index, [0; 6], false)
}

/// `RelicCmd.Obtain(relic, player)` for a relic instance that was set up before being handed over
/// (`SetupForPlayer`, fields assigned by an event): `state` is its initial slot contents.
pub fn obtain_with_state(cx: &mut Cx, p: PlayerId, id: RelicId, state: [i32; 6]) -> R<RelicRef> {
    obtain_configured(cx, p, id, None, state, false)
}

/// `relic.IsWax = true; RelicCmd.Obtain(relic, player)`
pub fn obtain_wax(cx: &mut Cx, p: PlayerId, id: RelicId) -> R<RelicRef> {
    obtain_configured(cx, p, id, None, [0; 6], true)
}

fn obtain_configured(cx: &mut Cx, p: PlayerId, id: RelicId, index: Option<usize>, state: [i32; 6], is_wax: bool) -> R<RelicRef> {
    let uid = RelicRef::new(p, cx.next_relic_uid);
    cx.next_relic_uid += 1;
    let inst = RelicInst { id, uid, is_wax, is_melted: false, stack_count: 1, floor_added: cx.total_floor, state };
    crate::coverage::hit(crate::coverage::Kind::Relic, id as usize);
    cx.g.note_listener(crate::registry::reg().relic_masks[id as usize]);
    let relics = &mut cx.g.player_mut(p).relics;
    match index {
        Some(i) => {
            let n = relics.len();
            relics.insert(i.min(n), inst)
        }
        None => relics.push(inst),
    }
    if !id.def().stackable {
        crate::run::remove_relic_from_grab_bags(cx.g, p, id);
    }
    cx.log(LogEvent::RelicObtained { relic: id });
    relic_b(id).after_obtained(cx, uid)?;
    Ok(uid)
}

/// `RelicCmd.Remove(relic)`
pub fn remove(cx: &mut Cx, relic: RelicRef) -> R {
    let Some(owner) = cx.relic_owner(relic) else { return Ok(()) };
    let relics = &mut cx.g.players[owner.idx()].relics;
    let Some(i) = relics.iter().position(|r| r.uid == relic) else { return Ok(()) };
    let inst = relics.remove(i);
    // `AfterRemoved` runs on the detached instance; put it back temporarily so handles resolve.
    cx.g.removed_relic = Some((owner, inst.clone()));
    let r = relic_b(inst.id).after_removed(cx, relic);
    cx.g.removed_relic = None;
    r
}

/// `RelicCmd.Replace(original, replacement)`
pub fn replace(cx: &mut Cx, original: RelicRef, replacement: RelicId) -> R<RelicRef> {
    let owner = original.owner();
    let index = cx.player(owner).relics.iter().position(|r| r.uid == original);
    remove(cx, original)?;
    obtain_at(cx, owner, replacement, index)
}

/// `RelicCmd.Melt(relic)`
pub fn melt(cx: &mut Cx, relic: RelicRef) -> R {
    let Some(r) = cx.relic_mut(relic) else { return Ok(()) };
    assert!(r.is_wax && !r.is_melted, "relic is not meltable");
    r.is_melted = true;
    let id = r.id;
    relic_b(id).after_removed(cx, relic)
}
