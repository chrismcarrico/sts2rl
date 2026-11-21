// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for EnergyNextTurnPower {
    fn after_energy_reset(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player) await PlayerCmd.GainEnergy(Amount, player);`
        if cx.player_of(me.owner) == Some(player) {
            let amount = cx.power(me).amount;
            PlayerCmd::gain_energy(cx, player, Dec::from_i32(amount))?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for EnergyNextTurnPower {}
