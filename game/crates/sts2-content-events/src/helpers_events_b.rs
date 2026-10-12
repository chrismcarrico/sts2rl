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

/// `CardCmd.TransformToRandom(card, Rng, style)` with the event's own `Rng`:
/// `new CardTransformation(original).GetReplacement(rng)` (out of combat), then `CardCmd.Transform`.
pub fn transform_to_random(cx: &mut Cx, original: CardUid) -> R {
    let replacement = run::with_rng(cx.g, RngSel::Event, |g, r| CardFactory::create_random_card_for_transform(g, original, false, r));
    CardCmd::transform(cx, original, replacement)?;
    Ok(())
}

/// `CardCmd.TransformTo<T>(card, style)`: a new `T` created through the run state replaces `card`.
pub fn transform_to(cx: &mut Cx, original: CardUid, id: CardId) -> R {
    let replacement = run::create_card(cx.g, id);
    CardCmd::transform(cx, original, replacement)?;
    Ok(())
}

/// `Owner.Potions`: the potions in the belt, in slot order, with their slot index.
pub fn potions(g: &Game) -> Vec<(u8, PotionId)> {
    g.player.potions.iter().enumerate().filter_map(|(i, p)| p.as_ref().map(|p| (i as u8, p.id))).collect()
}

/// `RelicModel.SpawnsPets` (true for `Byrdpip`, `BoundPhylactery` and `PhylacteryUnbound` only).
fn spawns_pets(r: RelicId) -> bool {
    matches!(r, RelicId::Byrdpip | RelicId::BoundPhylactery | RelicId::PhylacteryUnbound)
}

/// `RelicModel.IsTradable`
pub fn is_tradable(g: &Game, r: &RelicInst) -> bool {
    if relic_b(r.id).is_used_up(g, r.uid) {
        return false;
    }
    // HasUponPickupEffect
    if r.id.def().upon_pickup {
        return false;
    }
    if r.is_melted {
        return false;
    }
    if spawns_pets(r.id) {
        return false;
    }
    !matches!(r.id.def().rarity, RelicRarity::Starter | RelicRarity::Event | RelicRarity::Ancient)
}

/// `GetValidRelics(player)`: `player.Relics.Where(r => r.IsTradable)` (`RanwidTheElder`, `RelicTrader`).
pub fn valid_relics(g: &Game) -> Vec<(RelicRef, RelicId)> {
    g.player.relics.iter().filter(|r| is_tradable(g, r)).map(|r| (r.uid, r.id)).collect()
}

/// `Owner.Character.PotionPool.GetUnlockedPotions(..).Concat(ModelDb.PotionPool<SharedPotionPool>().GetUnlockedPotions(..))`
pub fn character_and_shared_potions(g: &Game) -> Vec<PotionId> {
    relic_bag::potion_options(g, &[])
}
