// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for PrepTimePower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::VigorPower, me.owner, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PrepTimePower {}
