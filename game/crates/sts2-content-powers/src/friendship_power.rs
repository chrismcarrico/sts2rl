// PORT-STATUS: stub
//! `FriendshipPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FriendshipPower.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FriendshipPower : PowerModel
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

pub struct FriendshipPower;

impl Hooks<PowerRef> for FriendshipPower {}

impl PowerBehavior for FriendshipPower {
    fn ported(&self) -> bool {
        false
    }
}
