// PORT-STATUS: done
//! `RupturePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RupturePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterDamageReceived, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RupturePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> playedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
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
//         if (CombatState.CurrentSide != Owner.Side)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().playedCards.Add(cardPlay.Card, 0);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage > 0 && CombatState.CurrentSide == Owner.Side)
//         {
//             if (cardSource == null || !GetInternalData<Data>().playedCards.ContainsKey(cardSource))
//             {
//                 await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//             }
//             else
//             {
//                 GetInternalData<Data>().playedCards[cardSource] += Amount;
//             }
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && GetInternalData<Data>().playedCards.Remove(cardPlay.Card, out var value))
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, value, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RupturePower;

// `Data.playedCards` lives in `PowerInst::cards` (card -> accumulated Strength).

hooks! { impl Hooks<PowerRef> for RupturePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner.Creature != Owner)`
        if cx.owner_creature(play.card) != me.owner {
            return Ok(());
        }
        if cx.combat().side != cx.creature(me.owner).side {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        cx.power_mut(me).cards.push((play.card, 0));
        Ok(())
    }

    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage > 0 && cx.combat().side == cx.creature(me.owner).side {
            let amount = cx.power(me).amount;
            let entry = card_source.and_then(|c| cx.power(me).cards.iter().position(|(k, _)| *k == c));
            match entry {
                None => {
                    PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, Dec::from_i32(amount), Some(me.owner), None)?;
                }
                Some(i) => cx.power_mut(me).cards[i].1 += amount,
            }
        }
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && playedCards.Remove(..)`
        if cx.owner_creature(play.card) == me.owner {
            if let Some(i) = cx.power(me).cards.iter().position(|(k, _)| *k == play.card) {
                let (_, value) = cx.power_mut(me).cards.remove(i);
                PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, Dec::from_i32(value), Some(me.owner), None)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for RupturePower {}
