// PORT-STATUS: stub
//! `PaleBlueDotPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PaleBlueDotPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterModifyingHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PaleBlueDotPower : PowerModel
// {
//     public const string cardPlayThresholdKey = "CardPlay";
//     public const int cardPlayThresholdValue = 5;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CardPlay", 5m));
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry c) => c.HappenedLastPlayerTurn(player) && c.CardPlay.Card.Owner == Owner.Player);
//         if (num < DynamicVars["CardPlay"].IntValue)
//         {
//             return count;
//         }
//         return count + (decimal)Amount;
//     }
//     public override Task AfterModifyingHandDraw()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaleBlueDotPower;

impl Hooks<PowerRef> for PaleBlueDotPower {}

impl PowerBehavior for PaleBlueDotPower {
    fn ported(&self) -> bool {
        false
    }
}
