// PORT-STATUS: stub
//! `BorrowedTimePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BorrowedTimePower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombat, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BorrowedTimePower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         modifiedCost = originalCost + (decimal)Amount;
//         return true;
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

pub struct BorrowedTimePower;

impl Hooks<PowerRef> for BorrowedTimePower {}

impl PowerBehavior for BorrowedTimePower {
    fn ported(&self) -> bool {
        false
    }
}
