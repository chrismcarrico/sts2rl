// PORT-STATUS: stub
//! `LeadershipPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/LeadershipPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class LeadershipPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner == dealer)
//         {
//             return 0m;
//         }
//         if (Owner.Side != dealer.Side)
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

pub struct LeadershipPower;

impl Hooks<PowerRef> for LeadershipPower {}

impl PowerBehavior for LeadershipPower {
    fn ported(&self) -> bool {
        false
    }
}
