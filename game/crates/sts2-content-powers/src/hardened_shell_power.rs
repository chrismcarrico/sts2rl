// PORT-STATUS: stub
//! `HardenedShellPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HardenedShellPower.cs`
//
// Hooks overridden in C#: ModifyHpLostBeforeOstyLate, AfterModifyingHpLostBeforeOsty, AfterDamageReceived, BeforeSideTurnStart
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, DisplayAmount, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HardenedShellPower : PowerModel
// {
//     private class Data
//     {
//         public decimal damageReceivedThisTurn;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override int DisplayAmount => (int)Math.Max(0m, (decimal)Amount - GetInternalData<Data>().damageReceivedThisTurn);
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override decimal ModifyHpLostBeforeOstyLate(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return amount;
//         }
//         if (amount == 0m)
//         {
//             return amount;
//         }
//         return Math.Min(amount, (decimal)Amount - GetInternalData<Data>().damageReceivedThisTurn);
//     }
//     public override Task AfterModifyingHpLostBeforeOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (result.WasFullyBlocked)
//         {
//             return Task.CompletedTask;
//         }
//         Data internalData = GetInternalData<Data>();
//         internalData.damageReceivedThisTurn += (decimal)result.UnblockedDamage;
//         InvokeDisplayAmountChanged();
//         if (internalData.damageReceivedThisTurn >= (decimal)Amount)
//         {
//             Owner.HpDisplay = HpDisplay.InfiniteWithNumbers;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         GetInternalData<Data>().damageReceivedThisTurn = 0m;
//         InvokeDisplayAmountChanged();
//         Owner.HpDisplay = HpDisplay.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HardenedShellPower;

impl Hooks<PowerRef> for HardenedShellPower {}

impl PowerBehavior for HardenedShellPower {
    fn ported(&self) -> bool {
        false
    }
}
