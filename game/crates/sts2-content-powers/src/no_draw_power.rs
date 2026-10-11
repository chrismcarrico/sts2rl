// PORT-STATUS: stub
//! `NoDrawPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoDrawPower.cs`
//
// Hooks overridden in C#: ShouldDraw, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoDrawPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldDraw(Player player, bool fromHandDraw)
//     {
//         if (fromHandDraw)
//         {
//             return true;
//         }
//         if (player != Owner.Player)
//         {
//             return true;
//         }
//         Flash();
//         return false;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoDrawPower;

impl Hooks<PowerRef> for NoDrawPower {}

impl PowerBehavior for NoDrawPower {
    fn ported(&self) -> bool {
        false
    }
}
