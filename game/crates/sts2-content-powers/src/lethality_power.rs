// PORT-STATUS: stub
//! `LethalityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/LethalityPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class LethalityPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner.Creature != Owner)
//         {
//             return 1m;
//         }
//         CardPile pile;
//         if (cardSource != null)
//         {
//             pile = cardSource.Pile;
//             if (pile != null && pile.Type == PileType.Play && cardSource.CurrentPlayIndex > 0)
//             {
//                 return 1m;
//             }
//         }
//         int num = CombatManager.Instance.History.CardPlaysStarted.Count((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Type == CardType.Attack && e.CardPlay.Card.Owner.Creature == Owner);
//         pile = cardSource.Pile;
//         int num2 = ((pile != null && pile.Type == PileType.Play) ? 1 : 0);
//         if (num > num2)
//         {
//             return 1m;
//         }
//         return 1m + (decimal)Amount / 100m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LethalityPower;

impl Hooks<PowerRef> for LethalityPower {}

impl PowerBehavior for LethalityPower {
    fn ported(&self) -> bool {
        false
    }
}
