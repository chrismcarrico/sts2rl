// PORT-STATUS: done
//! `GravityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GravityPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GravityPower : PowerModel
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
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value);
//         if (value > 0)
//         {
//             await CreatureCmd.Damage(choiceContext, Owner.CombatState.HittableEnemies, value, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GravityPower;

// `Data.amountsForPlayedCards` lives in `PowerInst::cards` (card -> Amount when the play started).

hooks! { impl Hooks<PowerRef> for GravityPower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(cx.card(play.card).owner) {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        let amount = cx.power(me).amount;
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        let value = match cx.power(me).cards.iter().position(|(k, _)| *k == play.card) {
            Some(i) => cx.power_mut(me).cards.remove(i).1,
            None => 0,
        };
        if value > 0 {
            let targets = cx.hittable_enemies();
            CreatureCmd::damage(cx, &targets, Dec::from_i32(value), ValueProp::UNPOWERED, Some(me.owner), None)?;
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

impl PowerBehavior for GravityPower {}
