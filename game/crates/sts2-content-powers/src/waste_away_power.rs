// PORT-STATUS: done
//! `WasteAwayPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/WasteAwayPower.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class WasteAwayPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner.Player)
//         {
//             return amount;
//         }
//         return amount - (decimal)Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WasteAwayPower;

hooks! { impl Hooks<PowerRef> for WasteAwayPower {
    fn modify_max_energy(&self, g: &Game, me: PowerRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return amount;`
        if g.player_of(me.owner) != Some(player) {
            return amount;
        }
        amount - Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for WasteAwayPower {}
