// PORT-STATUS: stub
//! `ChildOfTheStarsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ChildOfTheStarsPower.cs`
//
// Hooks overridden in C#: AfterStarsSpent
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ChildOfTheStarsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterStarsSpent(int amount, Player spender)
//     {
//         if (amount > 0 && spender == Owner.Player)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount * amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChildOfTheStarsPower;

impl Hooks<PowerRef> for ChildOfTheStarsPower {}

impl PowerBehavior for ChildOfTheStarsPower {
    fn ported(&self) -> bool {
        false
    }
}
