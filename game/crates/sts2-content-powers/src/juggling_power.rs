// PORT-STATUS: done
//! `JugglingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/JugglingPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, InitInternalData, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class JugglingPower : PowerModel
// {
//     private class Data
//     {
//         public int attacksPlayedThisTurn;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         GetInternalData<Data>().attacksPlayedThisTurn = CombatManager.Instance.History.CardPlaysStarted.Count((CardPlayStartedEntry e) => e.CardPlay.Card.Type == CardType.Attack && e.CardPlay.Card.Owner.Creature == Owner && e.HappenedThisTurn(CombatState));
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player || cardPlay.Card.Type != CardType.Attack)
//         {
//             return;
//         }
//         GetInternalData<Data>().attacksPlayedThisTurn++;
//         if (GetInternalData<Data>().attacksPlayedThisTurn == 3)
//         {
//             Flash();
//             for (int i = 0; i < Amount; i++)
//             {
//                 CardModel card = cardPlay.Card.CreateClone();
//                 await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Hand, Owner.Player);
//             }
//         }
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().attacksPlayedThisTurn = 0;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JugglingPower;

/// `Data.attacksPlayedThisTurn`
const ATTACKS_PLAYED_THIS_TURN: usize = 0;

hooks! { impl Hooks<PowerRef> for JugglingPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner != Owner.Player || cardPlay.Card.Type != CardType.Attack`
        if Some(cx.card(play.card).owner) != cx.owner_of(me) || cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        cx.power_mut(me).data[ATTACKS_PLAYED_THIS_TURN] += 1;
        if cx.power(me).data[ATTACKS_PLAYED_THIS_TURN] == 3 {
            let mut i = 0;
            while i < cx.power(me).amount {
                let card = card::create_clone(cx.g, play.card);
                CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Hand, true, CardPilePosition::Bottom)?;
                i += 1;
            }
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        cx.power_mut(me).data[ATTACKS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl PowerBehavior for JugglingPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        let g: &Game = cx.g;
        let count = g
            .card_plays_started()
            // MP: `e.CardPlay.Card.Owner.Creature == Owner`
            .filter(|(e, play)| g.card(play.card).ty() == CardType::Attack && g.owner_creature(play.card) == me.owner && e.happened_this_turn(g))
            .count() as i32;
        cx.power_mut(me).data[ATTACKS_PLAYED_THIS_TURN] = count;
        Ok(())
    }
}
