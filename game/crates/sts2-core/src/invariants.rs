//! State invariants checked by the fuzzer after every step.

use crate::api::{Context, Sim};
use crate::state::*;
use crate::types::*;

/// Returns a description of the first violated invariant, if any.
pub fn check(sim: &mut Sim) -> Result<(), String> {
    let ctx = sim.context();
    let terminal = matches!(ctx, Context::RunOver { .. } | Context::GameOver | Context::CombatOver { .. });
    let acting = sim.acting_players();
    if !terminal && acting.is_empty() {
        return Err(format!("no player can act in {ctx:?}"));
    }
    for &p in &acting {
        if sim.legal_actions_for(p).is_empty() {
            return Err(format!("no legal actions for acting {p:?} in {ctx:?}"));
        }
    }
    let g = &sim.g;
    for p in g.player_ids() {
        let cr = g.creature(p.creature());
        if !cr.is_player || cr.player != Some(p) {
            return Err(format!("creature {:?} is not {p:?}'s", p.creature()));
        }
        if cr.hp < 0 || cr.hp > cr.max_hp {
            return Err(format!("{p:?} hp {} outside 0..={}", cr.hp, cr.max_hp));
        }
        if cr.max_hp < 1 && !g.lost {
            return Err(format!("{p:?} max hp {}", cr.max_hp));
        }
        let pl = g.player(p);
        if pl.id != p {
            return Err(format!("player in slot {p:?} has id {:?}", pl.id));
        }
        if pl.gold < 0 {
            return Err(format!("{p:?} gold {}", pl.gold));
        }
        if let Some(r) = pl.relics.iter().find(|r| r.uid.owner() != p) {
            return Err(format!("{p:?} holds {:?} ({:?}) of {:?}", r.uid, r.id, r.uid.owner()));
        }
        if let Some(x) = pl.potions.iter().flatten().find(|x| x.uid.owner() != p) {
            return Err(format!("{p:?} holds {:?} ({:?}) of {:?}", x.uid, x.id, x.uid.owner()));
        }
    }
    for (i, c) in g.creatures.iter().enumerate() {
        if c.block < 0 || c.block > 999_999_999 {
            return Err(format!("creature {i} block {}", c.block));
        }
        if c.in_combat && (c.hp < 0 || c.hp > c.max_hp) {
            return Err(format!("creature {i} hp {} outside 0..={}", c.hp, c.max_hp));
        }
        if c.is_pet && c.pet_owner.is_none_or(|o| o.idx() >= g.players.len()) {
            return Err(format!("pet {i} has no owner"));
        }
    }
    // Every deck card is live, in its owner's deck pile, and listed once.
    let mut seen = vec![0u8; g.cards.len()];
    for p in g.player_ids() {
        for &c in &g.player(p).deck {
            let ci = g.cards.get(c.0 as usize).ok_or_else(|| format!("deck card {c:?} out of range"))?;
            if !ci.live || ci.pile != PileType::Deck || ci.owner != p {
                return Err(format!("{p:?} deck card {c:?} ({:?}) live={} pile={:?} owner={:?}", ci.id, ci.live, ci.pile, ci.owner));
            }
            seen[c.0 as usize] += 1;
        }
    }
    if let Some(cb) = g.combat.as_deref() {
        if cb.pcs.len() != g.players.len() {
            return Err(format!("{} player combat states for {} players", cb.pcs.len(), g.players.len()));
        }
        if cb.in_progress {
            for p in g.player_ids() {
                let pc = &cb.pcs[p.idx()];
                if pc.hand.len() > MAX_CARDS_IN_HAND {
                    return Err(format!("{p:?} hand size {}", pc.hand.len()));
                }
                if pc.energy < 0 || pc.stars < 0 {
                    return Err(format!("{p:?} energy {} stars {}", pc.energy, pc.stars));
                }
                for pile in ALL_PILES {
                    for &c in pc.pile(pile) {
                        let ci = g.cards.get(c.0 as usize).ok_or_else(|| format!("{pile:?} card {c:?} out of range"))?;
                        if !ci.live || ci.pile != pile || ci.owner != p {
                            return Err(format!("{p:?} {pile:?} card {c:?} ({:?}) live={} pile={:?} owner={:?}", ci.id, ci.live, ci.pile, ci.owner));
                        }
                        seen[c.0 as usize] += 1;
                    }
                }
                if pc.orbs.len() as i32 > pc.orb_capacity.max(0) {
                    return Err(format!("{p:?}: {} orbs in {} slots", pc.orbs.len(), pc.orb_capacity));
                }
                if let Some(o) = pc.orbs.iter().find(|o| o.uid.owner() != p) {
                    return Err(format!("{p:?} holds orb {:?} of {:?}", o.uid, o.uid.owner()));
                }
                if let Some(&pet) = pc.pets.iter().find(|&&pet| g.creature(pet).pet_owner != Some(p)) {
                    return Err(format!("{p:?} lists pet {pet:?} owned by {:?}", g.creature(pet).pet_owner));
                }
            }
            for &e in cb.enemies.iter().chain(cb.allies.iter()) {
                if g.creatures.get(e.0 as usize).is_none() {
                    return Err(format!("combat creature {e:?} does not resolve"));
                }
            }
        }
    }
    if let Some(i) = seen.iter().position(|n| *n > 1) {
        return Err(format!("card {i} ({:?}) is in {} piles", g.cards[i].id, seen[i]));
    }
    if let Some((req, _)) = sim.pending_choice() {
        if req.player.idx() >= g.players.len() {
            return Err(format!("choice for missing {:?}", req.player));
        }
    }
    Ok(())
}
