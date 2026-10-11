// PORT-STATUS: stub
//! `DiamondDiademPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DiamondDiademPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DiamondDiademPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 0.5m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DiamondDiademPower;

impl Hooks<PowerRef> for DiamondDiademPower {}

impl PowerBehavior for DiamondDiademPower {
    fn ported(&self) -> bool {
        false
    }
}
