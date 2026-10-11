// PORT-STATUS: done
//! `TerritorialPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TerritorialPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TerritorialPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TerritorialPower;

hooks! { impl Hooks<PowerRef> for TerritorialPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = cx.power(me).amount;
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, Dec::from_i32(amount), Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for TerritorialPower {}
