// PORT-STATUS: stub
//! `ReboundPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReboundPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayResultPileTypeAndPosition, AfterModifyingCardPlayResultPileOrPosition, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReboundPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override (PileType, CardPilePosition) ModifyCardPlayResultPileTypeAndPosition(CardModel card, bool isAutoPlay, ResourceInfo resources, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return (pileType, position);
//         }
//         if (pileType != PileType.Discard)
//         {
//             return (pileType, position);
//         }
//         return (PileType.Draw, CardPilePosition.Top);
//     }
//     public override async Task AfterModifyingCardPlayResultPileOrPosition(CardModel card, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature == Owner)
//         {
//             Flash();
//             await PowerCmd.Decrement(this);
//         }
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

pub struct ReboundPower;

impl Hooks<PowerRef> for ReboundPower {}

impl PowerBehavior for ReboundPower {
    fn ported(&self) -> bool {
        false
    }
}
