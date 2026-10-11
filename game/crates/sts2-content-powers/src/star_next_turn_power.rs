// PORT-STATUS: stub
//! `StarNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StarNextTurnPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StarNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await PlayerCmd.GainStars(Amount, player);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StarNextTurnPower;

impl Hooks<PowerRef> for StarNextTurnPower {}

impl PowerBehavior for StarNextTurnPower {
    fn ported(&self) -> bool {
        false
    }
}
