// PORT-STATUS: done
//! `DrawCardsNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DrawCardsNextTurnPower.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DrawCardsNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner.Player)
//         {
//             return count;
//         }
//         if (AmountOnTurnStart == 0)
//         {
//             return count;
//         }
//         return count + (decimal)Amount;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner) && AmountOnTurnStart != 0)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DrawCardsNextTurnPower;

hooks! { impl Hooks<PowerRef> for DrawCardsNextTurnPower {
    fn modify_hand_draw(&self, g: &Game, me: PowerRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return count;`
        if g.player_of(me.owner) != Some(player) {
            return count;
        }
        if g.power(me).amount_on_turn_start == 0 {
            return count;
        }
        count + Dec::from_i32(g.power(me).amount)
    }

    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) && cx.power(me).amount_on_turn_start != 0 {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for DrawCardsNextTurnPower {}
