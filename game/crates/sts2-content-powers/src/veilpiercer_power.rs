// PORT-STATUS: stub
//! `VeilpiercerPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VeilpiercerPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VeilpiercerPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         if (!card.Keywords.Contains(CardKeyword.Ethereal))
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
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Keywords.Contains(CardKeyword.Ethereal))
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

pub struct VeilpiercerPower;

impl Hooks<PowerRef> for VeilpiercerPower {}

impl PowerBehavior for VeilpiercerPower {
    fn ported(&self) -> bool {
        false
    }
}
