// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for SoarPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        g.power_var(PowerId::SoarPower, Var::DamageDecrease) / Dec::from_i32(100)
    }
}}

impl PowerBehavior for SoarPower {}
