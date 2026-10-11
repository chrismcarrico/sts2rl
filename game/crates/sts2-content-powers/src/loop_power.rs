// PORT-STATUS: stub
//! `LoopPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/LoopPower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class LoopPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player && player.PlayerCombatState.OrbQueue.Orbs.Count != 0)
//         {
//             for (int i = 0; i < Amount; i++)
//             {
//                 await OrbCmd.Passive(choiceContext, player.PlayerCombatState.OrbQueue.Orbs[0], null);
//                 await Cmd.Wait(0.25f);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LoopPower;

impl Hooks<PowerRef> for LoopPower {}

impl PowerBehavior for LoopPower {
    fn ported(&self) -> bool {
        false
    }
}
