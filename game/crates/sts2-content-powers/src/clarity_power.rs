// PORT-STATUS: stub
//! `ClarityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ClarityPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ClarityPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         return count + 1m;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ClarityPower;

impl Hooks<PowerRef> for ClarityPower {}

impl PowerBehavior for ClarityPower {
    fn ported(&self) -> bool {
        false
    }
}
