// PORT-STATUS: stub
//! `InfiniteBladesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InfiniteBladesPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InfiniteBladesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             Flash();
//             await Shiv.CreateInHand(Owner.Player, Amount, combatState);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfiniteBladesPower;

impl Hooks<PowerRef> for InfiniteBladesPower {}

impl PowerBehavior for InfiniteBladesPower {
    fn ported(&self) -> bool {
        false
    }
}
