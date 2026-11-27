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
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner.Player)`
        let player = cx.card(play.card).owner;
        if cx.player_of(me.owner) == Some(player) {
            let amount = Dec::from_i32(cx.power(me).amount);
            PlayerCmd::gain_stars(cx, player, amount)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for TheSealedThronePower {}
