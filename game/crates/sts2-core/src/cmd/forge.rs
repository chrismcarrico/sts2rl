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
pub fn sovereign_blades(g: &Game, include_exhausted: bool) -> Vec<CardUid> {
    let cb = g.combat();
    ALL_PILES
        .iter()
        .flat_map(|p| cb.pcs[0].pile(*p).iter().copied())
        .filter(|&c| {
            let ci = g.card(c);
            ci.id == CardId::SovereignBlade && !ci.is_dupe && (include_exhausted || ci.pile != PileType::Exhaust)
        })
        .collect()
}

/// `ForgeCmd.Forge(amount, player, source)`: returns the non-exhausted blades.
pub fn forge(cx: &mut Cx, amount: Dec, source: Option<ModelRef>) -> R<Vec<CardUid>> {
    if hook::is_over_or_ending(cx.g) {
        return Ok(Vec::new());
    }
    let mut blades = sovereign_blades(cx.g, false);
    if blades.is_empty() {
        let blade = combat::create_card(cx.g, CardId::SovereignBlade);
        card_b(CardId::SovereignBlade).on_created_through_forge(cx.g, blade);
        card_pile::add_generated_card_to_combat(cx, blade, PileType::Hand, true, CardPilePosition::Bottom)?;
        blades.push(blade);
    }
    // IncreaseSovereignBladeDamage
    for b in sovereign_blades(cx.g, true) {
        card_b(CardId::SovereignBlade).on_forged(cx.g, b, amount);
    }
    hook::after_forge(cx, amount, source)?;
    Ok(blades)
}
