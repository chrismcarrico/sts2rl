// PORT-STATUS: stub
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

pub struct SlothPower;

impl Hooks<PowerRef> for SlothPower {}

impl PowerBehavior for SlothPower {
    fn ported(&self) -> bool {
        false
    }
}
