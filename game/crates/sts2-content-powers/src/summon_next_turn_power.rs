// PORT-STATUS: stub
//! `SummonNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SummonNextTurnPower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SummonNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonStatic));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player && AmountOnTurnStart != 0)
//         {
//             await OstyCmd.Summon(choiceContext, Owner.Player, Amount, this);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SummonNextTurnPower;

impl Hooks<PowerRef> for SummonNextTurnPower {}

impl PowerBehavior for SummonNextTurnPower {
    fn ported(&self) -> bool {
        false
    }
}
