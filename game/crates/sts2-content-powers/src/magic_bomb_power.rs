// PORT-STATUS: done
//! `MagicBombPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MagicBombPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd, AfterDeath
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MagicBombPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner) && Applier != null && !Applier.IsDead)
//         {
//             Flash();
//             await Cmd.Wait(0.25f);
//             await CreatureCmd.Damage(choiceContext, Owner, Amount, ValueProp.Unpowered, Owner, null);
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MagicBombPower;

hooks! { impl Hooks<PowerRef> for MagicBombPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) && cx.power(me).applier.is_some_and(|a| !cx.is_dead(a)) {
            let amount = cx.power(me).amount;
            CreatureCmd::damage_one(cx, me.owner, Dec::from_i32(amount), ValueProp::UNPOWERED, Some(me.owner), None)?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && Some(creature) == cx.power(me).applier {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for MagicBombPower {}
