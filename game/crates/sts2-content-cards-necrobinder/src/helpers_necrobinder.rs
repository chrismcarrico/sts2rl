//! Helpers shared by the `necrobinder` package's classes in this crate (owned by that package).
//!
//! The three helpers below mirror static methods of *other content classes* that the cards call
//! (`Soul.Create`, `Osty.CheckMissingWithAnim`, `DoomPower.DoomKill` / `GetDoomedCreatures`). Content crates
//! cannot call each other, so each is composed here from public engine pieces only; a core request
//! (`port/core_requests/necrobinder.md`) asks for named `sts2_core::shared` versions.

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `Soul.Create(owner, amount, combatState)`: `amount` fresh `Soul` combat cards (no pile yet).
pub fn soul_create(g: &mut Game, amount: i32) -> Vec<CardUid> {
    let mut list = Vec::new();
    for _ in 0..amount {
        list.push(combat::create_card(g, CardId::Soul));
    }
    list
}

/// `Osty.CheckMissingWithAnim(owner)`: `owner.IsOstyMissing` (the shake is presentation).
pub fn osty_check_missing(g: &Game) -> bool {
    g.is_osty_missing()
}

/// `DoomPower.GetDoomedCreatures(creatures)`: those whose Doom is at least their current HP
/// (`GetPower<DoomPower>()?.IsOwnerDoomed()`, i.e. `Owner.CurrentHp <= Amount`).
pub fn get_doomed_creatures(g: &Game, creatures: &[CreatureId]) -> Vec<CreatureId> {
    creatures.iter().copied().filter(|&c| g.get_power(c, PowerId::DoomPower).is_some_and(|p| g.creature(c).hp <= g.power(p).amount)).collect()
}

/// `DoomPower.DoomKill(creatures)` (same body as the one in `doom_power.rs`).
pub fn doom_kill(cx: &mut Cx, creatures: &[CreatureId]) -> R {
    if creatures.is_empty() {
        return Ok(());
    }
    for &creature in creatures {
        CreatureCmd::kill(cx, creature, false)?;
    }
    hook::after_died_to_doom(cx, creatures)
}
