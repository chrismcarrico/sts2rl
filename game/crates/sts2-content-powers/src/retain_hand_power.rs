// PORT-STATUS: done
//! `RetainHandPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RetainHandPower.cs`
//
// Hooks overridden in C#: ShouldFlush, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RetainHandPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldFlush(Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RetainHandPower;

hooks! { impl Hooks<PowerRef> for RetainHandPower {
    fn should_flush(&self, g: &Game, me: PowerRef, player: PlayerId) -> bool {
        // MP: `if (player != Owner.Player) return true;`
        if g.player_of(me.owner) != Some(player) {
            return true;
        }
        false
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for RetainHandPower {}
