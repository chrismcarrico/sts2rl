// PORT-STATUS: stub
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

pub struct PoisonPower;

impl Hooks<PowerRef> for PoisonPower {}

impl PowerBehavior for PoisonPower {
    fn ported(&self) -> bool {
        false
    }
}
