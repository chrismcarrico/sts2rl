// PORT-STATUS: stub
//! `EnragePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EnragePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EnragePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Type == CardType.Skill)
//         {
//             await Cmd.Wait(0.5f);
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EnragePower;

impl Hooks<PowerRef> for EnragePower {}

impl PowerBehavior for EnragePower {
    fn ported(&self) -> bool {
        false
    }
}
