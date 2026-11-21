//! Helpers shared by the `events-b` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// The usual event damage: `CreatureCmd.Damage(ctx, Owner.Creature, amount, Unblockable | Unpowered, null, null)`.
pub fn hp_loss(cx: &mut Cx, amount: Dec) -> R {
    CreatureCmd::damage_one(cx, cx.player_creature(), amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
    Ok(())
}

/// `Owner.Potions`: the potions in the belt, in slot order, with their slot index.
pub fn potions(g: &Game) -> Vec<(u8, PotionId)> {
    g.players[0].potions.iter().enumerate().filter_map(|(i, p)| p.as_ref().map(|p| (i as u8, p.id))).collect()
}

/// `GetValidRelics(player)`: `player.Relics.Where(r => r.IsTradable)` (`RanwidTheElder`, `RelicTrader`).
pub fn valid_relics(g: &Game) -> Vec<(RelicRef, RelicId)> {
    g.players[0].relics.iter().filter(|r| shared::relics::is_tradable(g, r)).map(|r| (r.uid, r.id)).collect()
}
