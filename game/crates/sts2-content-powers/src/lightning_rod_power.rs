// PORT-STATUS: done
//! `LightningRodPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/LightningRodPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class LightningRodPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await OrbCmd.Channel<LightningOrb>(new ThrowingPlayerChoiceContext(), Owner.Player);
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LightningRodPower;

hooks! { impl Hooks<PowerRef> for LightningRodPower {
    fn after_energy_reset(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            OrbCmd::channel(cx, player, OrbId::LightningOrb)?;
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for LightningRodPower {}
