// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for MasterPlannerPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner.Player) return;`
        if Some(cx.card(play.card).owner) != cx.owner_of(me) {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Skill {
            return Ok(());
        }
        CardCmd::apply_keyword(cx.g, play.card, Keywords::SLY);
        Ok(())
    }

}}

impl PowerBehavior for MasterPlannerPower {}
