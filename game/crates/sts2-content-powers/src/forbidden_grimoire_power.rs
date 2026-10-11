// PORT-STATUS: stub
//! `ForbiddenGrimoirePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ForbiddenGrimoirePower.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ForbiddenGrimoirePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         for (int i = 0; i < Amount; i++)
//         {
//             room.AddExtraReward(Owner.Player, new CardRemovalReward(Owner.Player));
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ForbiddenGrimoirePower;

impl Hooks<PowerRef> for ForbiddenGrimoirePower {}

impl PowerBehavior for ForbiddenGrimoirePower {
    fn ported(&self) -> bool {
        false
    }
}
