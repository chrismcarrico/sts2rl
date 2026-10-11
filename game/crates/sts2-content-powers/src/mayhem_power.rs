// PORT-STATUS: stub
//! `MayhemPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MayhemPower.cs`
//
// Hooks overridden in C#: AfterAutoPrePlayPhaseEntered
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MayhemPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterAutoPrePlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             await CardPileCmd.AutoPlayFromDrawPile(choiceContext, Owner.Player, Amount, CardPilePosition.Top, forceExhaust: false);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MayhemPower;

impl Hooks<PowerRef> for MayhemPower {}

impl PowerBehavior for MayhemPower {
    fn ported(&self) -> bool {
        false
    }
}
