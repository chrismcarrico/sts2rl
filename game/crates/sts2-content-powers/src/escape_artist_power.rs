// PORT-STATUS: stub
//! `EscapeArtistPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EscapeArtistPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EscapeArtistPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             if (Amount > 1)
//             {
//                 await PowerCmd.Decrement(this);
//             }
//             if (Amount == 1)
//             {
//                 StartPulsing();
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EscapeArtistPower;

impl Hooks<PowerRef> for EscapeArtistPower {}

impl PowerBehavior for EscapeArtistPower {
    fn ported(&self) -> bool {
        false
    }
}
