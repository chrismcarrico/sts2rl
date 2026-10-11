// PORT-STATUS: stub
//! `TaintedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TaintedPower.cs`
//
// Hooks overridden in C#: ModifyDamageAdditive, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TaintedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TaintedPower;

impl Hooks<PowerRef> for TaintedPower {}

impl PowerBehavior for TaintedPower {
    fn ported(&self) -> bool {
        false
    }
}
