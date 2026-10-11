// PORT-STATUS: stub
//! `CuriousPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CuriousPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CuriousPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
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
//         if (originalCost <= 0m)
//         {
//             return false;
//         }
//         modifiedCost = originalCost - (decimal)Amount;
//         if (modifiedCost < 0m)
//         {
//             modifiedCost = 0m;
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CuriousPower;

impl Hooks<PowerRef> for CuriousPower {}

impl PowerBehavior for CuriousPower {
    fn ported(&self) -> bool {
        false
    }
}
