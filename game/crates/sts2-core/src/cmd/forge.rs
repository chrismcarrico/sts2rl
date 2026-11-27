//! Port of `ForgeCmd` (the Regent's Sovereign Blade).

use crate::cmd::card_pile;
use crate::combat;
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::registry::card_b;
use crate::state::*;
use crate::types::*;

/// `ForgeCmd.GetSovereignBlades(player, includeExhausted)`
pub fn sovereign_blades(g: &Game, p: PlayerId, include_exhausted: bool) -> Vec<CardUid> {
    let pc = g.pc(p);
    ALL_PILES
        .iter()
        .flat_map(|pile| pc.pile(*pile).iter().copied())
        .filter(|&c| {
            let ci = g.card(c);
            ci.id == CardId::SovereignBlade && !ci.is_dupe && (include_exhausted || ci.pile != PileType::Exhaust)
        })
        .collect()
}

/// `ForgeCmd.Forge(amount, player, source)`: returns the non-exhausted blades.
pub fn forge(cx: &mut Cx, p: PlayerId, amount: Dec, source: Option<ModelRef>) -> R<Vec<CardUid>> {
    if hook::is_over_or_ending(cx.g) {
        return Ok(Vec::new());
    }
    let mut blades = sovereign_blades(cx.g, p, false);
    if blades.is_empty() {
        let blade = combat::create_card(cx.g, p, CardId::SovereignBlade);
        card_b(CardId::SovereignBlade).on_created_through_forge(cx.g, blade);
        card_pile::add_generated_card_to_combat(cx, blade, PileType::Hand, true, CardPilePosition::Bottom)?;
        blades.push(blade);
    }
    // IncreaseSovereignBladeDamage
    for b in sovereign_blades(cx.g, p, true) {
        card_b(CardId::SovereignBlade).on_forged(cx.g, b, amount);
    }
    hook::after_forge(cx, p, amount, source)?;
    Ok(blades)
}
