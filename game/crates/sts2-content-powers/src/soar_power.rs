// PORT-STATUS: stub
//! `SoarPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SoarPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SoarPower : PowerModel
// {
//     private const string _damageDecreaseKey = "DamageDecrease";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("DamageDecrease", 50m));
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
//         return DynamicVars["DamageDecrease"].BaseValue / 100m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SoarPower;

impl Hooks<PowerRef> for SoarPower {}

impl PowerBehavior for SoarPower {
    fn ported(&self) -> bool {
        false
    }
}
