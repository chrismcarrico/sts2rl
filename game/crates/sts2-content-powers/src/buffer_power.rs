// PORT-STATUS: stub
//! `BufferPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BufferPower.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOstyLate, AfterModifyingHpLostAfterOsty
// Other overrides: Type, StackType, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BufferPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHpLostAfterOstyLate(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return amount;
//         }
//         return 0m;
//     }
//     public override async Task AfterModifyingHpLostAfterOsty()
//     {
//         await PowerCmd.Decrement(this);
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return (decimal)((combatState.Players.Count - 1) * 2 + 1) * amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BufferPower;

impl Hooks<PowerRef> for BufferPower {}

impl PowerBehavior for BufferPower {
    fn ported(&self) -> bool {
        false
    }
}
