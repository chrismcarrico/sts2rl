// PORT-STATUS: stub
//! `IntangiblePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/IntangiblePower.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterModifyingHpLostAfterOsty, ModifyDamageCap, AfterModifyingDamageAmount, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class IntangiblePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return amount;
//         }
//         if (target != Owner)
//         {
//             return amount;
//         }
//         if (amount < 1m)
//         {
//             return amount;
//         }
//         return 1m;
//     }
//     public override Task AfterModifyingHpLostAfterOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageCap(Creature? target, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return decimal.MaxValue;
//         }
//         return 1m;
//     }
//     public override Task AfterModifyingDamageAmount(CardModel? cardSource)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IntangiblePower;

impl Hooks<PowerRef> for IntangiblePower {}

impl PowerBehavior for IntangiblePower {
    fn ported(&self) -> bool {
        false
    }
}
