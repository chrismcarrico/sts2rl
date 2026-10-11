// PORT-STATUS: stub
//! `FreePowerPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FreePowerPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FreePowerPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         if (card.Type != CardType.Power)
//         {
//             return false;
//         }
//         bool flag;
//         switch (card.Pile?.Type)
//         {
//         case PileType.Hand:
//         case PileType.Play:
//             flag = true;
//             break;
//         default:
//             flag = false;
//             break;
//         }
//         if (!flag)
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Type == CardType.Power)
//         {
//             bool flag;
//             switch (cardPlay.Card.Pile?.Type)
//             {
//             case PileType.Hand:
//             case PileType.Play:
//                 flag = true;
//                 break;
//             default:
//                 flag = false;
//                 break;
//             }
//             if (flag)
//             {
//                 await PowerCmd.Decrement(this);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FreePowerPower;

impl Hooks<PowerRef> for FreePowerPower {}

impl PowerBehavior for FreePowerPower {
    fn ported(&self) -> bool {
        false
    }
}
