//! Helpers shared by the `monsters-misc` package's classes in this crate (owned by that package).
//! The multiplayer helpers here are used by every monster package of this crate (same owner).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `CardPileCmd.AddToCombatAndPreview<T>(targets, pileType, count, ...)`: `count` copies of `id`
/// for each target's player, target by target (a dead target gets none).
// MP: the targets of a monster move are every player creature (`CombatState.PlayerCreatures`).
pub fn add_to_combat_and_preview_targets(cx: &mut Cx, targets: &[CreatureId], id: CardId, pile: PileType, count: i32) -> R {
    for &t in targets {
        let Some(p) = cx.player_of(t) else { continue };
        CardPileCmd::add_to_combat_and_preview(cx, p, id, pile, count, false, CardPilePosition::Bottom)?;
    }
    Ok(())
}

/// `Creature.ScaleHpForMultiplayer(hp, CombatState.Encounter, Players.Count, actIndex)`.
pub fn scale_hp(g: &Game, hp: Dec) -> Dec {
    let encounter = g.combat.as_deref().and_then(|c| c.encounter);
    combat::scale_hp_for_multiplayer(g, hp, encounter)
}
