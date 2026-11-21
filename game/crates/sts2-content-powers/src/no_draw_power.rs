// PORT-STATUS: done
//! `NoDrawPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoDrawPower.cs`
//
// Hooks overridden in C#: ShouldDraw, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoDrawPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldDraw(Player player, bool fromHandDraw)
//     {
//         if (fromHandDraw)
//         {
//             return true;
//         }
//         if (player != Owner.Player)
//         {
//             return true;
//         }
//         Flash();
//         return false;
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

pub struct NoDrawPower;

hooks! { impl Hooks<PowerRef> for NoDrawPower {
    fn should_draw(&self, g: &Game, me: PowerRef, player: PlayerId, from_hand_draw: bool) -> bool {
        if from_hand_draw {
            return true;
        }
        // MP: `if (player != Owner.Player) return true;`
        if g.player_of(me.owner) != Some(player) {
            return true;
        }
        false
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for NoDrawPower {}
