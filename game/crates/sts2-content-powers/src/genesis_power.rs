// PORT-STATUS: stub
//! `GenesisPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GenesisPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GenesisPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             Flash();
//             await PlayerCmd.GainStars(Amount, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GenesisPower;

impl Hooks<PowerRef> for GenesisPower {}

impl PowerBehavior for GenesisPower {
    fn ported(&self) -> bool {
        false
    }
}
