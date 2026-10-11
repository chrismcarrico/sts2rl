// PORT-STATUS: stub
//! `VoidFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VoidFormPower.cs`
//
// Hooks overridden in C#: BeforePowerAmountChanged, TryModifyEnergyCostInCombatLate, TryModifyStarCost, AfterCardPlayed, BeforeSideTurnStart
// Other overrides: Type, StackType, InitInternalData, BeforeApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VoidFormPower : PowerModel
// {
//     private class Data
//     {
//         public int cardsPlayedThisTurn;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforePowerAmountChanged(PowerModel power, decimal amount, Creature target, Creature? applier, CardModel? cardSource)
//     {
//         if (power != this)
//         {
//             return Task.CompletedTask;
//         }
//         HideTemporaryZeroCostVisual();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeApplied(Creature target, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         HideTemporaryZeroCostVisual();
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (ShouldSkip(card))
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override bool TryModifyStarCost(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (ShouldSkip(card))
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay != null && !cardPlay.IsAutoPlay && cardPlay.IsLastInSeries)
//         {
//             GetInternalData<Data>().cardsPlayedThisTurn++;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().cardsPlayedThisTurn = 0;
//         return Task.CompletedTask;
//     }
//     private bool ShouldSkip(CardModel card)
//     {
//         bool flag = card.Owner.Creature != Owner;
//         bool flag2 = flag;
//         if (!flag2)
//         {
//             bool flag3;
//             switch (card.Pile?.Type)
//             {
//             case PileType.Hand:
//             case PileType.Play:
//                 flag3 = true;
//                 break;
//             default:
//                 flag3 = false;
//                 break;
//             }
//             flag2 = !flag3;
//         }
//         if (!flag2)
//         {
//             return GetInternalData<Data>().cardsPlayedThisTurn >= Amount;
//         }
//         return true;
//     }
//     private void HideTemporaryZeroCostVisual()
//     {
//         GetInternalData<Data>().cardsPlayedThisTurn = 999999999;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VoidFormPower;

impl Hooks<PowerRef> for VoidFormPower {}

impl PowerBehavior for VoidFormPower {
    fn ported(&self) -> bool {
        false
    }
}
