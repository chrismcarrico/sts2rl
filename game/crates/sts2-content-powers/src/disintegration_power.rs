// PORT-STATUS: done
//! `DisintegrationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DisintegrationPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEndLate
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DisintegrationPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEndLate(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await CreatureCmd.Damage(choiceContext, Owner, Amount, ValueProp.Unpowered, Owner, null);
//             VfxCmd.PlayOnCreatureCenter(Owner, "vfx/vfx_attack_blunt");
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DisintegrationPower;

hooks! { impl Hooks<PowerRef> for DisintegrationPower {
    fn after_side_turn_end_late(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = cx.power(me).amount;
            CreatureCmd::damage_one(cx, me.owner, Dec::from_i32(amount), ValueProp::UNPOWERED, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for DisintegrationPower {}
