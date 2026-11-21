// PORT-STATUS: done
//! `AfterimagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AfterimagePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AfterimagePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value) && value > 0)
//         {
//             await CreatureCmd.GainBlock(Owner, value, ValueProp.Unpowered, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// `Data.amountsForPlayedCards` (`Dictionary<CardModel, int>`) lives in `PowerInst::cards`.

pub struct AfterimagePower;

hooks! { impl Hooks<PowerRef> for AfterimagePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner.Creature != Owner)`
        if cx.owner_creature(play.card) != me.owner {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        let amount = cx.power(me).amount;
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && amountsForPlayedCards.Remove(..)`
        if cx.owner_creature(play.card) == me.owner {
            if let Some(i) = cx.power(me).cards.iter().position(|(k, _)| *k == play.card) {
                let (_, value) = cx.power_mut(me).cards.remove(i);
                if value > 0 {
                    CreatureCmd::gain_block(cx, me.owner, Dec::from_i32(value), ValueProp::UNPOWERED, None)?;
                }
            }
        }
        Ok(())
    }

}}

impl PowerBehavior for AfterimagePower {}
