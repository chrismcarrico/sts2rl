//! Helpers shared by the `monsters-glory` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `new DamageCmd.Attack(damage).FromMonster(this).Execute(null)`
pub fn attack(cx: &mut Cx, me: CreatureId, damage: i32) -> R {
    DamageCmd::attack(Dec::from_i32(damage)).from_monster(me).execute(cx)?;
    Ok(())
}

/// `DamageCmd.Attack(damage).WithHitCount(hits).FromMonster(this).Execute(null)`
pub fn multi_attack(cx: &mut Cx, me: CreatureId, damage: i32, hits: i32) -> R {
    DamageCmd::attack(Dec::from_i32(damage)).with_hit_count(hits).from_monster(me).execute(cx)?;
    Ok(())
}

/// `Wither._fakeUpgradeLevel` (card `state` slot; only the card's title reads it).
pub const WITHER_FAKE_UPGRADE_LEVEL: usize = 0;

/// `Wither.FakeUpgrade()`: `FakeUpgradeLevel++; DynamicVars.Damage.UpgradeValueBy(3m)`.
pub fn wither_fake_upgrade(g: &mut Game, card: CardUid) {
    let c = g.card_mut(card);
    c.state[WITHER_FAKE_UPGRADE_LEVEL] += 1;
    c.add_var(Var::Damage, Dec::from_i32(3));
}

/// `DampenPower.AddCaster(creature)`: the power keeps its `HashSet<Creature> casters` as a bit set over
/// creature handles in `data[0..4]` (see `dampen_power.rs`).
pub fn dampen_add_caster(g: &mut Game, power: PowerRef, creature: CreatureId) {
    let i = creature.0 as usize;
    assert!(i < 128, "DampenPower caster set holds creature handles below 128");
    g.power_mut(power).data[i / 32] |= 1i32 << (i % 32);
}
