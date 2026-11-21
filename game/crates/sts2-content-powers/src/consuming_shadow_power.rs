// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for ConsumingShadowPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) && !cx.combat().pcs[0].orbs.is_empty() {
            let mut i = 0;
            while i < cx.power(me).amount {
                OrbCmd::evoke_last(cx, PlayerId::SOLO, true)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for ConsumingShadowPower {}
