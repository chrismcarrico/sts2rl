// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for LoopPower {
    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, _player: PlayerId) -> R {
        // player == Owner.Player
        if cx.creature(me.owner).is_player && !cx.combat().pcs[0].orbs.is_empty() {
            let mut i = 0;
            while i < cx.power(me).amount {
                // `OrbQueue.Orbs[0]`, re-read every iteration.
                let orb = cx.combat().pcs[0].orbs[0].uid;
                OrbCmd::passive(cx, orb, None)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for LoopPower {}
