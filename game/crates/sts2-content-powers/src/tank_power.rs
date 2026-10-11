// PORT-STATUS: stub
//! `TankPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TankPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TankPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         foreach (Creature item in CombatState.GetTeammatesOf(Owner))
//         {
//             if (item.IsAlive && item.IsPlayer && item != Owner)
//             {
//                 await PowerCmd.Apply<GuardedPower>(new ThrowingPlayerChoiceContext(), item, Amount, Owner, null);
//             }
//         }
//     }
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
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TankPower;

impl Hooks<PowerRef> for TankPower {}

impl PowerBehavior for TankPower {
    fn ported(&self) -> bool {
        false
    }
}
