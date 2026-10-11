// PORT-STATUS: stub
//! `EnergyNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EnergyNextTurnPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EnergyNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await PlayerCmd.GainEnergy(Amount, player);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EnergyNextTurnPower;

impl Hooks<PowerRef> for EnergyNextTurnPower {}

impl PowerBehavior for EnergyNextTurnPower {
    fn ported(&self) -> bool {
        false
    }
}
