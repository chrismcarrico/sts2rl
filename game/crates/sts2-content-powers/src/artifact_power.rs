// PORT-STATUS: stub
//! `ArtifactPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ArtifactPower.cs`
//
// Hooks overridden in C#: TryModifyPowerAmountReceived, AfterModifyingPowerAmountReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ArtifactPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override bool TryModifyPowerAmountReceived(PowerModel canonicalPower, Creature target, decimal amount, Creature? _, out decimal modifiedAmount)
//     {
//         if (target != Owner)
//         {
//             modifiedAmount = amount;
//             return false;
//         }
//         if (canonicalPower.GetTypeForAmount(amount) != PowerType.Debuff)
//         {
//             modifiedAmount = amount;
//             return false;
//         }
//         if (!canonicalPower.IsVisible)
//         {
//             modifiedAmount = amount;
//             return false;
//         }
//         modifiedAmount = 0m;
//         return true;
//     }
//     public override async Task AfterModifyingPowerAmountReceived(PowerModel power)
//     {
//         await PowerCmd.Decrement(this);
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return amount + (decimal)combatState.Players.Count - 1m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ArtifactPower;

impl Hooks<PowerRef> for ArtifactPower {}

impl PowerBehavior for ArtifactPower {
    fn ported(&self) -> bool {
        false
    }
}
