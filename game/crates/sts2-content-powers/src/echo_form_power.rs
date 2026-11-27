// PORT-STATUS: done
//! `EchoFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EchoFormPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayCount, AfterModifyingCardPlayCount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EchoFormPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return playCount;
//         }
//         int num = CombatManager.Instance.History.CardPlaysStarted.Count((CardPlayStartedEntry e) => e.Actor == Owner && e.CardPlay.IsFirstInSeries && e.HappenedThisTurn(CombatState));
//         if (num >= Amount)
//         {
//             return playCount;
//         }
//         return playCount + 1;
//     }
//     public override Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: history entries are filtered by the power owner (`e.Actor == Owner`).

pub struct EchoFormPower;

// DROPPED(AfterModifyingCardPlayCount): only `Flash()`.
hooks! { impl Hooks<PowerRef> for EchoFormPower {
    fn modify_card_play_count(&self, g: &Game, me: PowerRef, _card: CardUid, _target: Option<CreatureId>, play_count: i32) -> i32 {
        // MP: `if (card.Owner.Creature != Owner)`
        if g.owner_creature(_card) != me.owner {
            return play_count;
        }
        let num = g.card_plays_started().filter(|(e, play)| e.actor == Some(me.owner) && play.is_first_in_series() && e.happened_this_turn(g)).count() as i32;
        if num >= g.power(me).amount {
            return play_count;
        }
        play_count + 1
    }
}}

impl PowerBehavior for EchoFormPower {}
