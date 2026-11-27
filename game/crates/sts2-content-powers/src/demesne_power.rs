// PORT-STATUS: done
//! `DemesnePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DemesnePower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, ModifyMaxEnergy
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DemesnePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         return count + (decimal)Amount;
//     }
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

pub struct DemesnePower;

hooks! { impl Hooks<PowerRef> for DemesnePower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.player_of(me.owner) != Some(player) {
            return count;
        }
        count + Dec::from_i32(g.power(me).amount)
    }

    fn modify_max_energy(&self, g: &Game, me: PowerRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return amount;`
        if g.player_of(me.owner) != Some(player) {
            return amount;
        }
        amount + Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for DemesnePower {}
