// PORT-STATUS: done
//! `RitualPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RitualPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RitualPower : PowerModel
// {
//     private bool _wasJustAppliedByEnemy;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new IHoverTip[1] { HoverTipFactory.FromPower<StrengthPower>() };
//     private bool WasJustAppliedByEnemy
//     {
//         get
//         {
//             return _wasJustAppliedByEnemy;
//         }
//         set
//         {
//             AssertMutable();
//             _wasJustAppliedByEnemy = value;
//         }
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (Owner.IsEnemy)
//         {
//             WasJustAppliedByEnemy = true;
//         }
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             if (WasJustAppliedByEnemy)
//             {
//                 WasJustAppliedByEnemy = false;
//                 return;
//             }
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RitualPower;

/// `_wasJustAppliedByEnemy`
const WAS_JUST_APPLIED_BY_ENEMY: usize = 0;

hooks! { impl Hooks<PowerRef> for RitualPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            if cx.power(me).data[WAS_JUST_APPLIED_BY_ENEMY] != 0 {
                cx.power_mut(me).data[WAS_JUST_APPLIED_BY_ENEMY] = 0;
                return Ok(());
            }
            let amount = cx.power(me).amount;
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, Dec::from_i32(amount), Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for RitualPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if cx.creature(me.owner).is_enemy() {
            cx.power_mut(me).data[WAS_JUST_APPLIED_BY_ENEMY] = 1;
        }
        Ok(())
    }
}
