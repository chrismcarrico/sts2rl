// PORT-STATUS: done
//! `PyrePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PyrePower.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PyrePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner.Player)
//         {
//             return amount;
//         }
//         return amount + (decimal)Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PyrePower;

hooks! { impl Hooks<PowerRef> for PyrePower {
    fn modify_max_energy(&self, g: &Game, me: PowerRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return amount;`
        if g.owner_of(me) != Some(player) {
            return amount;
        }
        amount + Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for PyrePower {}
