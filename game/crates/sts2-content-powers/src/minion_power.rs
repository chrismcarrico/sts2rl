// PORT-STATUS: stub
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

impl Hooks<PowerRef> for MinionPower {}

impl PowerBehavior for MinionPower {
    fn ported(&self) -> bool {
        false
    }
}
