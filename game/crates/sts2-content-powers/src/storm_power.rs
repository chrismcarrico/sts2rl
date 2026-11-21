// PORT-STATUS: done
//! `StormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StormPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StormPower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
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
//         if (cardPlay.Card.Owner == Owner.Player && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var lightning) && lightning > 0)
//         {
//             Flash();
//             for (int i = 0; i < lightning; i++)
//             {
//                 await OrbCmd.Channel<LightningOrb>(choiceContext, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StormPower;

// `Data.amountsForPlayedCards` (`Dictionary<CardModel, int>`) lives in `PowerInst::cards`.

hooks! { impl Hooks<PowerRef> for StormPower {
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
        // `Dictionary.Remove(card, out lightning)`
        let Some(pos) = cx.power(me).cards.iter().position(|(c, _)| *c == play.card) else { return Ok(()) };
        let (_, lightning) = cx.power_mut(me).cards.remove(pos);
        if lightning > 0 {
            for _ in 0..lightning {
                OrbCmd::channel(cx, cx.owner(me), OrbId::LightningOrb)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for StormPower {}
