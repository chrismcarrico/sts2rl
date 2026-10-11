// PORT-STATUS: stub
//! `ConsumingShadowPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ConsumingShadowPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ConsumingShadowPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner) && Owner.Player.PlayerCombatState.OrbQueue.Orbs.Count != 0)
//         {
//             for (int i = 0; i < Amount; i++)
//             {
//                 await OrbCmd.EvokeLast(choiceContext, Owner.Player);
//                 await Cmd.Wait(0.25f);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ConsumingShadowPower;

impl Hooks<PowerRef> for ConsumingShadowPower {}

impl PowerBehavior for ConsumingShadowPower {
    fn ported(&self) -> bool {
        false
    }
}
