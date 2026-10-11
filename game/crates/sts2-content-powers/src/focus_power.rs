// PORT-STATUS: done
//! `FocusPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FocusPower.cs`
//
// Hooks overridden in C#: ModifyOrbValue
// Other overrides: Type, StackType, AllowNegative
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FocusPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool AllowNegative => true;
//     public override decimal ModifyOrbValue(OrbModel orb, decimal value)
//     {
//         if (Owner.Player != orb.Owner)
//         {
//             return value;
//         }
//         return Math.Max(value + (decimal)Amount, 0m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FocusPower;

hooks! { impl Hooks<PowerRef> for FocusPower {
    fn modify_orb_value(&self, g: &Game, me: PowerRef, _orb: &OrbInst, value: Dec) -> Dec {
        // Owner.Player != orb.Owner
        if !g.creature(me.owner).is_player {
            return value;
        }
        (value + Dec::from_i32(g.power(me).amount)).max(Dec::ZERO)
    }
}}

impl PowerBehavior for FocusPower {}
