// PORT-STATUS: stub
//! `MasterPlannerPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MasterPlannerPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MasterPlannerPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Skill)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         CardCmd.ApplyKeyword(cardPlay.Card, CardKeyword.Sly);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MasterPlannerPower;

impl Hooks<PowerRef> for MasterPlannerPower {}

impl PowerBehavior for MasterPlannerPower {
    fn ported(&self) -> bool {
        false
    }
}
