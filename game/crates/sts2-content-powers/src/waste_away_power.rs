// PORT-STATUS: stub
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

impl Hooks<PowerRef> for WasteAwayPower {}

impl PowerBehavior for WasteAwayPower {
    fn ported(&self) -> bool {
        false
    }
}
