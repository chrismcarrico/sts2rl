// PORT-STATUS: stub
//! `HatchPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HatchPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HatchPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HatchPower;

impl Hooks<PowerRef> for HatchPower {}

impl PowerBehavior for HatchPower {
    fn ported(&self) -> bool {
        false
    }
}
