// PORT-STATUS: done
//! `ClarityPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ClarityPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ClarityPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         return count + 1m;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ClarityPower;

hooks! { impl Hooks<PowerRef> for ClarityPower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.player_of(me.owner) != Some(player) {
            return count;
        }
        count + Dec::ONE
    }

    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ClarityPower {}
