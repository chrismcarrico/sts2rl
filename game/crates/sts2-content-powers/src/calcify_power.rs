// PORT-STATUS: stub
//! `CalcifyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CalcifyPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CalcifyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!(dealer?.Monster is Osty))
//         {
//             return 0m;
//         }
//         if (Owner != dealer.PetOwner?.Creature)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CalcifyPower;

impl Hooks<PowerRef> for CalcifyPower {}

impl PowerBehavior for CalcifyPower {
    fn ported(&self) -> bool {
        false
    }
}
