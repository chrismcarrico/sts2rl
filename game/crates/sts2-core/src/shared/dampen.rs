//! `DampenPower`'s caster set, which `MagiKnight` adds itself to.
//!
//! `Data.casters` (a `HashSet<Creature>`) is a bit set over creature handles in `PowerInst::data[0..4]`.
//! Only membership, removal and emptiness are ever queried.

use crate::state::*;

/// `casters.Contains(creature)`
pub fn casters_contains(g: &Game, power: PowerRef, creature: CreatureId) -> bool {
    let i = creature.0 as usize;
    i < 128 && g.power(power).data[i / 32] & (1i32 << (i % 32)) != 0
}

/// `DampenPower.AddCaster(creature)`
pub fn add_caster(g: &mut Game, power: PowerRef, creature: CreatureId) {
    let i = creature.0 as usize;
    assert!(i < 128, "DampenPower caster set holds creature handles below 128");
    g.power_mut(power).data[i / 32] |= 1i32 << (i % 32);
}
