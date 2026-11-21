//! State invariants checked by the fuzzer after every step.

use crate::api::{Context, Sim};
use crate::state::*;
use crate::types::*;

/// Returns a description of the first violated invariant, if any.
pub fn check(sim: &mut Sim) -> Result<(), String> {
    let ctx = sim.context();
    let n_legal = sim.legal_actions().len();
    let terminal = matches!(ctx, Context::RunOver { .. } | Context::GameOver | Context::CombatOver { .. });
    if !terminal && n_legal == 0 {
        return Err(format!("no legal actions in {ctx:?}"));
    }
    let g = &sim.g;
    let p = g.creature(CreatureId::PLAYER);
    if p.hp < 0 || p.hp > p.max_hp {
        return Err(format!("player hp {} outside 0..={}", p.hp, p.max_hp));
    }
    if p.max_hp < 1 && !g.lost {
        return Err(format!("player max hp {}", p.max_hp));
    }
    if g.players[0].gold < 0 {
        return Err(format!("gold {}", g.players[0].gold));
    }
    for (i, c) in g.creatures.iter().enumerate() {
        if c.block < 0 || c.block > 999_999_999 {
            return Err(format!("creature {i} block {}", c.block));
        }
        if c.in_combat && (c.hp < 0 || c.hp > c.max_hp) {
            return Err(format!("creature {i} hp {} outside 0..={}", c.hp, c.max_hp));
        }
    }
    // Every deck card is live, in the deck pile, and listed once.
    let mut seen = vec![0u8; g.cards.len()];
    for &c in &g.players[0].deck {
        let ci = g.cards.get(c.0 as usize).ok_or_else(|| format!("deck card {c:?} out of range"))?;
        if !ci.live || ci.pile != PileType::Deck {
            return Err(format!("deck card {c:?} ({:?}) live={} pile={:?}", ci.id, ci.live, ci.pile));
        }
        seen[c.0 as usize] += 1;
    }
    if let Some(cb) = g.combat.as_deref() {
        if cb.in_progress {
            if cb.pcs[0].hand.len() > MAX_CARDS_IN_HAND {
                return Err(format!("hand size {}", cb.pcs[0].hand.len()));
            }
            if cb.pcs[0].energy < 0 || cb.pcs[0].stars < 0 {
                return Err(format!("energy {} stars {}", cb.pcs[0].energy, cb.pcs[0].stars));
            }
            for pile in ALL_PILES {
                for &c in cb.pcs[0].pile(pile) {
                    let ci = g.cards.get(c.0 as usize).ok_or_else(|| format!("{pile:?} card {c:?} out of range"))?;
                    if !ci.live || ci.pile != pile {
                        return Err(format!("{pile:?} card {c:?} ({:?}) live={} pile={:?}", ci.id, ci.live, ci.pile));
                    }
                    seen[c.0 as usize] += 1;
                }
            }
            for &e in cb.enemies.iter().chain(cb.allies.iter()) {
                if g.creatures.get(e.0 as usize).is_none() {
                    return Err(format!("combat creature {e:?} does not resolve"));
                }
            }
            if cb.pcs[0].orbs.len() as i32 > cb.pcs[0].orb_capacity.max(0) {
                return Err(format!("{} orbs in {} slots", cb.pcs[0].orbs.len(), cb.pcs[0].orb_capacity));
            }
        }
    }
    if let Some(i) = seen.iter().position(|n| *n > 1) {
        return Err(format!("card {i} ({:?}) is in {} piles", g.cards[i].id, seen[i]));
    }
    if g.players[0].potions.iter().flatten().count() > g.players[0].potions.len() {
        return Err("more potions than slots".into());
    }
    Ok(())
}
