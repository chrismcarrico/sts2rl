// PORT-STATUS: stub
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

impl Hooks<PowerRef> for TheSealedThronePower {}

impl PowerBehavior for TheSealedThronePower {
    fn ported(&self) -> bool {
        false
    }
}
