// PORT-STATUS: done
//! `DemisePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DemisePower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DemisePower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner, Amount, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DemisePower;

hooks! { impl Hooks<PowerRef> for DemisePower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage_one(cx, me.owner, amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for DemisePower {}
