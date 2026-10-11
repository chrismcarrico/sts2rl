// PORT-STATUS: stub
//! `PrepTimePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PrepTimePower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PrepTimePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Apply<VigorPower>(new ThrowingPlayerChoiceContext(), Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PrepTimePower;

impl Hooks<PowerRef> for PrepTimePower {}

impl PowerBehavior for PrepTimePower {
    fn ported(&self) -> bool {
        false
    }
}
