// PORT-STATUS: done
//! `MinionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MinionPower.cs`
//
// Other overrides: Type, StackType, ShouldPlayVfx, OwnerIsSecondaryEnemy, ShouldPowerBeRemovedAfterOwnerDeath, ShouldOwnerDeathTriggerFatal
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MinionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldPlayVfx => false;
//     public override bool OwnerIsSecondaryEnemy => true;
//     public override bool ShouldPowerBeRemovedAfterOwnerDeath()
//     {
//         return false;
//     }
//     public override bool ShouldOwnerDeathTriggerFatal()
//     {
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MinionPower;

// `OwnerIsSecondaryEnemy` is table-driven (`PowerDef::secondary_enemy`).
impl Hooks<PowerRef> for MinionPower {}

impl PowerBehavior for MinionPower {
    fn should_power_be_removed_after_owner_death(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }
    fn should_owner_death_trigger_fatal(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }
}
