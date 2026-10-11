// PORT-STATUS: stub
//! `RoyaltiesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RoyaltiesPower.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RoyaltiesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         room.AddExtraReward(Owner.Player, new GoldReward(Amount, Owner.Player));
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoyaltiesPower;

impl Hooks<PowerRef> for RoyaltiesPower {}

impl PowerBehavior for RoyaltiesPower {
    fn ported(&self) -> bool {
        false
    }
}
