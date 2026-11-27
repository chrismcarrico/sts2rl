// PORT-STATUS: done
//! `SlothPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SlothPower.cs`
//
// Hooks overridden in C#: ShouldPlay, BeforeCardPlayed, BeforeSideTurnStart
// Other overrides: Type, StackType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SlothPower : PowerModel
// {
//     private int _cardsPlayedThisTurn;
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => _cardsPlayedThisTurn;
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return true;
//         }
//         return _cardsPlayedThisTurn < Amount;
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn++;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `_cardsPlayedThisTurn`
pub const CARDS_PLAYED_THIS_TURN: usize = 0;

pub struct SlothPower;

hooks! { impl Hooks<PowerRef> for SlothPower {
    fn should_play(&self, g: &Game, me: PowerRef, _card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner.Creature != Owner) return true;`
        if g.owner_creature(_card) != me.owner {
            return true;
        }
        g.power(me).data[CARDS_PLAYED_THIS_TURN] < g.power(me).amount
    }
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner.Player) return;`
        if Some(cx.card(play.card).owner) != cx.player_of(me.owner) {
            return Ok(());
        }
        cx.power_mut(me).data[CARDS_PLAYED_THIS_TURN] += 1;
        Ok(())
    }
    fn before_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        cx.power_mut(me).data[CARDS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl PowerBehavior for SlothPower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        g.power(me).data[CARDS_PLAYED_THIS_TURN]
    }
}
