// PORT-STATUS: stub
//! `DrawCardsNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DrawCardsNextTurnPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DrawCardsNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         if (AmountOnTurnStart == 0)
//         {
//             return count;
//         }
//         return count + (decimal)Amount;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner) && AmountOnTurnStart != 0)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DrawCardsNextTurnPower;

impl Hooks<PowerRef> for DrawCardsNextTurnPower {}

impl PowerBehavior for DrawCardsNextTurnPower {
    fn ported(&self) -> bool {
        false
    }
}
