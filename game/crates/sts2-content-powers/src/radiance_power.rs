// PORT-STATUS: done
//! `RadiancePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RadiancePower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RadiancePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, player);
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RadiancePower;

hooks! { impl Hooks<PowerRef> for RadiancePower {
    fn after_energy_reset(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player) await PlayerCmd.GainEnergy(Energy, player);`
        if cx.player_of(me.owner) == Some(player) {
            let energy = cx.power_var(PowerId::RadiancePower, Var::Energy).trunc_i32();
            PlayerCmd::gain_energy(cx, player, Dec::from_i32(energy))?;
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for RadiancePower {}
