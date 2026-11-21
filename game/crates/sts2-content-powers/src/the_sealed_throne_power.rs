// PORT-STATUS: done
//! `TheSealedThronePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TheSealedThronePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TheSealedThronePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player)
//         {
//             Flash();
//             await PlayerCmd.GainStars(Amount, Owner.Player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheSealedThronePower;

hooks! { impl Hooks<PowerRef> for TheSealedThronePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, _play: &CardPlay) -> R {
        if cx.creature(me.owner).is_player {
            let amount = Dec::from_i32(cx.power(me).amount);
            PlayerCmd::gain_stars(cx, PlayerId::SOLO, amount)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for TheSealedThronePower {}
