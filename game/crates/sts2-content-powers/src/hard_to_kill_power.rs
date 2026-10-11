// PORT-STATUS: stub
//! `HardToKillPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HardToKillPower.cs`
//
// Hooks overridden in C#: ModifyDamageCap, AfterModifyingDamageAmount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HardToKillPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageCap(Creature? target, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return decimal.MaxValue;
//         }
//         return Amount;
//     }
//     public override Task AfterModifyingDamageAmount(CardModel? cardSource)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HardToKillPower;

impl Hooks<PowerRef> for HardToKillPower {}

impl PowerBehavior for HardToKillPower {
    fn ported(&self) -> bool {
        false
    }
}
