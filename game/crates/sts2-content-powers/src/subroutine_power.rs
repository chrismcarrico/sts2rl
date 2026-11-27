// PORT-STATUS: done
//! `SubroutinePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SubroutinePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SubroutinePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Power)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var energy) && energy > 0)
//         {
//             Flash();
//             for (int i = 0; i < energy; i++)
//             {
//                 await PlayerCmd.GainEnergy(1m, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SubroutinePower;

// `Data.amountsForPlayedCards` (`Dictionary<CardModel, int>`) lives in `PowerInst::cards`.

hooks! { impl Hooks<PowerRef> for SubroutinePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner.Player) return;`
        if Some(cx.card(play.card).owner) != cx.owner_of(me) {
            return Ok(());
        }
        if cx.card(play.card).ty() != CardType::Power {
            return Ok(());
        }
        // `Dictionary.Add` (throws on a duplicate key in C#).
        let amount = cx.power(me).amount;
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner.Player && amountsForPlayedCards.Remove(..) && .. > 0`
        if Some(cx.card(play.card).owner) != cx.owner_of(me) {
            return Ok(());
        }
        // `Dictionary.Remove(card, out energy)`
        let Some(pos) = cx.power(me).cards.iter().position(|(c, _)| *c == play.card) else { return Ok(()) };
        let (_, energy) = cx.power_mut(me).cards.remove(pos);
        if energy > 0 {
            for _ in 0..energy {
                PlayerCmd::gain_energy(cx, cx.owner(me), Dec::ONE)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for SubroutinePower {}
