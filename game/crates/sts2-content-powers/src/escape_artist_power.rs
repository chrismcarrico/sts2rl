// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for EscapeArtistPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            if cx.power(me).amount > 1 {
                PowerCmd::decrement(cx, me)?;
            }
            // `if (Amount == 1) StartPulsing()`: presentation.
        }
        Ok(())
    }
}}

impl PowerBehavior for EscapeArtistPower {}
