// PORT-STATUS: done
//! `StranglePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StranglePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StranglePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.InstancedPerApplier;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (Applier?.Player == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Applier.Player)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value))
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner, value, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `Applier.Player` is compared with the card's owner.

pub struct StranglePower;

// `Data.amountsForPlayedCards` lives in `PowerInst::cards` (card -> Amount when the play started).

hooks! { impl Hooks<PowerRef> for StranglePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `Applier?.Player == null` -> return; `cardPlay.Card.Owner != Applier.Player` -> return.
        let Some(applier_player) = cx.power(me).applier.and_then(|a| cx.player_of(a)) else { return Ok(()) };
        if cx.card(play.card).owner != applier_player {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        let amount = cx.power(me).amount;
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        if let Some(i) = cx.power(me).cards.iter().position(|(k, _)| *k == play.card) {
            let (_, value) = cx.power_mut(me).cards.remove(i);
            CreatureCmd::damage_one(cx, me.owner, Dec::from_i32(value), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for StranglePower {}
