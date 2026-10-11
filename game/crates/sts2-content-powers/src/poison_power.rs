// PORT-STATUS: done
//! `PoisonPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PoisonPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType, AmountLabelColor
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PoisonPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Color AmountLabelColor => PowerModel._normalAmountLabelColor;
//     private int TriggerCount
//     {
//         get
//         {
//             IEnumerable<Creature> source = from c in Owner.CombatState.GetOpponentsOf(Owner)
//                 where c.IsAlive
//                 select c;
//             return Math.Min(Amount, 1 + source.Sum((Creature a) => a.GetPowerAmount<AccelerantPower>()));
//         }
//     }
//     public int CalculateTotalDamageNextTurn()
//     {
//         decimal num = 0m;
//         int num2 = Math.Min(Amount, TriggerCount);
//         for (int i = 0; i < num2; i++)
//         {
//             decimal damage = Amount - i;
//             damage = Hook.ModifyDamage(Owner.CombatState.RunState, Owner.CombatState, Owner, null, damage, ValueProp.Unblockable | ValueProp.Unpowered, null, ModifyDamageHookType.All, CardPreviewMode.None, out IEnumerable<AbstractModel> _);
//             num += damage;
//         }
//         return (int)num;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         int iterations = TriggerCount;
//         for (int i = 0; i < iterations; i++)
//         {
//             await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner, Amount, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//             if (Owner.IsAlive)
//             {
//                 await PowerCmd.Decrement(this);
//             }
//             else
//             {
//                 await Cmd.CustomScaledWait(0.1f, 0.25f);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// DROPPED: CalculateTotalDamageNextTurn: only read by the health bar (`NHealthBar`).

/// `TriggerCount`
fn trigger_count(g: &Game, me: PowerRef) -> i32 {
    let sum: i32 = g.opponents_of(me.owner).into_iter().filter(|c| g.is_alive(*c)).map(|a| g.power_amount(a, PowerId::AccelerantPower)).sum();
    g.power(me).amount.min(1 + sum)
}

pub struct PoisonPower;

hooks! { impl Hooks<PowerRef> for PoisonPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        let iterations = trigger_count(cx.g, me);
        for _ in 0..iterations {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage_one(cx, me.owner, amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
            if cx.is_alive(me.owner) {
                PowerCmd::decrement(cx, me)?;
            }
        }
        Ok(())
    }

}}

impl PowerBehavior for PoisonPower {}
