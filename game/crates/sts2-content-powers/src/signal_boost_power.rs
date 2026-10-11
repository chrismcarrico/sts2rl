// PORT-STATUS: stub
//! `SignalBoostPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SignalBoostPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayCount, AfterModifyingCardPlayCount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SignalBoostPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return playCount;
//         }
//         if (card.Type != CardType.Power)
//         {
//             return playCount;
//         }
//         return playCount + 1;
//     }
//     public override async Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         await PowerCmd.Decrement(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SignalBoostPower;

impl Hooks<PowerRef> for SignalBoostPower {}

impl PowerBehavior for SignalBoostPower {
    fn ported(&self) -> bool {
        false
    }
}
