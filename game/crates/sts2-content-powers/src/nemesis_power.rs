// PORT-STATUS: done
//! `NemesisPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NemesisPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NemesisPower : PowerModel
// {
//     private bool _shouldApplyIntangible;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             _shouldApplyIntangible = !_shouldApplyIntangible;
//             if (_shouldApplyIntangible)
//             {
//                 Flash();
//                 await PowerCmd.Apply<IntangiblePower>(choiceContext, Owner, 1m, Owner, null);
//             }
//             else if (Owner.HasPower<IntangiblePower>())
//             {
//                 await PowerCmd.Remove(Owner.GetPower<IntangiblePower>());
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NemesisPower;

/// `_shouldApplyIntangible`
const SHOULD_APPLY_INTANGIBLE: usize = 0;

hooks! { impl Hooks<PowerRef> for NemesisPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let flag = cx.power(me).data[SHOULD_APPLY_INTANGIBLE] == 0;
            cx.power_mut(me).data[SHOULD_APPLY_INTANGIBLE] = flag as i32;
            if flag {
                PowerCmd::apply(cx, PowerId::IntangiblePower, me.owner, Dec::ONE, Some(me.owner), None)?;
            } else if let Some(intangible) = cx.get_power(me.owner, PowerId::IntangiblePower) {
                PowerCmd::remove(cx, intangible)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for NemesisPower {}
