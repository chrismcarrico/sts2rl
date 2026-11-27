// PORT-STATUS: done
//! `SpinnerPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpinnerPower.cs`
//
// Hooks overridden in C#: AfterEnergyReset
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpinnerPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<GlassOrb>()
//     });
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player == Owner.Player)
//         {
//             for (int i = 0; i < Amount; i++)
//             {
//                 await OrbCmd.Channel<GlassOrb>(new ThrowingPlayerChoiceContext(), Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpinnerPower;

hooks! { impl Hooks<PowerRef> for SpinnerPower {
    fn after_energy_reset(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            let mut i = 0;
            while i < cx.power(me).amount {
                OrbCmd::channel(cx, player, OrbId::GlassOrb)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for SpinnerPower {}
