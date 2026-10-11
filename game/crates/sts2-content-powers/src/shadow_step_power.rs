// PORT-STATUS: stub
//! `ShadowStepPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShadowStepPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShadowStepPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Apply<DoubleDamagePower>(new ThrowingPlayerChoiceContext(), Owner, Amount, Owner, null);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShadowStepPower;

impl Hooks<PowerRef> for ShadowStepPower {}

impl PowerBehavior for ShadowStepPower {
    fn ported(&self) -> bool {
        false
    }
}
