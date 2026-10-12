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
    shared::soul::create(g, amount)
}

/// `Osty.CheckMissingWithAnim(owner)`: `owner.IsOstyMissing` (the shake is presentation).
pub fn osty_check_missing(g: &Game) -> bool {
    g.is_osty_missing()
}

/// `DoomPower.GetDoomedCreatures(creatures)`: those whose Doom is at least their current HP
/// (`GetPower<DoomPower>()?.IsOwnerDoomed()`, i.e. `Owner.CurrentHp <= Amount`).
pub fn get_doomed_creatures(g: &Game, creatures: &[CreatureId]) -> Vec<CreatureId> {
    shared::doom::doomed_creatures(g, creatures)
}

/// `DoomPower.DoomKill(creatures)` (same body as the one in `doom_power.rs`).
pub fn doom_kill(cx: &mut Cx, creatures: &[CreatureId]) -> R {
    shared::doom::doom_kill(cx, creatures)
}
