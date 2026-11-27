// PORT-STATUS: done
//! `NoEnergyGainPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoEnergyGainPower.cs`
//
// Hooks overridden in C#: ModifyEnergyGain, AfterModifyingEnergyGain, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoEnergyGainPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override decimal ModifyEnergyGain(Player player, decimal amount)
//     {
//         if (player != Owner.Player)
//         {
//             return amount;
//         }
//         return 0m;
//     }
//     public override Task AfterModifyingEnergyGain()
//     {
//         Flash();
//         return Task.CompletedTask;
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

pub struct NoEnergyGainPower;

hooks! { impl Hooks<PowerRef> for NoEnergyGainPower {
    fn modify_energy_gain(&self, g: &Game, me: PowerRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner.Player) return amount;`
        if g.owner_of(me) != Some(player) {
            return amount;
        }
        Dec::ZERO
    }

    // DROPPED(AfterModifyingEnergyGain): only calls Flash().

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for NoEnergyGainPower {}
