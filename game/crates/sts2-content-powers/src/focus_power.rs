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
    fn modify_orb_value(&self, g: &Game, me: PowerRef, orb: &OrbInst, value: Dec) -> Dec {
        // MP: `if (Owner.Player != orb.Owner) return value;`
        if g.owner_of(me) != Some(g.owner(orb.uid)) {
            return value;
        }
        (value + Dec::from_i32(g.power(me).amount)).max(Dec::ZERO)
    }
}}

impl PowerBehavior for FocusPower {}
