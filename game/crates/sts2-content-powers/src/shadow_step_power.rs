// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for ShadowStepPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::DoubleDamagePower, me.owner, amount, Some(me.owner), None)?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for ShadowStepPower {}
