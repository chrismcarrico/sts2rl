// PORT-STATUS: stub
//! `AccuracyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AccuracyPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AccuracyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? card)
//     {
//         if (Owner != dealer)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         if (card == null)
//         {
//             return 0m;
//         }
//         if (!card.Tags.Contains(CardTag.Shiv))
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AccuracyPower;

impl Hooks<PowerRef> for AccuracyPower {}

impl PowerBehavior for AccuracyPower {
    fn ported(&self) -> bool {
        false
    }
}
