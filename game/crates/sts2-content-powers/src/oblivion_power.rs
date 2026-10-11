// PORT-STATUS: done
//! `OblivionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/OblivionPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class OblivionPower : PowerModel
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
//             await PowerCmd.Apply<DoomPower>(choiceContext, Owner, value, Applier, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Player)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OblivionPower;

// `Data.amountsForPlayedCards` (`Dictionary<CardModel, int>`) is `PowerInst::cards`.

hooks! { impl Hooks<PowerRef> for OblivionPower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // Applier?.Player == null (the card-owner check that follows is always true in single player).
        if !cx.power(me).applier.is_some_and(|a| cx.creature(a).is_player) {
            return Ok(());
        }
        let amount = cx.power(me).amount;
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        if let Some(i) = cx.power(me).cards.iter().position(|(c, _)| *c == play.card) {
            let (_, value) = cx.power_mut(me).cards.remove(i);
            let applier = cx.power(me).applier;
            PowerCmd::apply(cx, PowerId::DoomPower, me.owner, Dec::from_i32(value), applier, None)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Player {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for OblivionPower {}
