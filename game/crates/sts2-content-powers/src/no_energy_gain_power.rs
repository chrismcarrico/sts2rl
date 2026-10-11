// PORT-STATUS: stub
//! `NoEnergyGainPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoEnergyGainPower.cs`
//
// Hooks overridden in C#: ModifyEnergyGain, AfterModifyingEnergyGain, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoEnergyGainPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override decimal ModifyEnergyGain(Player player, decimal amount)
//     {
//         if (player != Owner.Player)
//         {
//             return amount;
//         }
//         return 0m;
//     }
//     public override Task AfterModifyingEnergyGain()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoEnergyGainPower;

impl Hooks<PowerRef> for NoEnergyGainPower {}

impl PowerBehavior for NoEnergyGainPower {
    fn ported(&self) -> bool {
        false
    }
}
