// PORT-STATUS: done
//! `RegenPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RegenPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RegenPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner) && !Owner.IsDead)
//         {
//             Flash();
//             await CreatureCmd.Heal(Owner, Amount);
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RegenPower;

hooks! { impl Hooks<PowerRef> for RegenPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) && !cx.is_dead(me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::heal(cx, me.owner, amount)?;
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` override (listed in "Other overrides") is ported here.
impl PowerBehavior for RegenPower {
    // MP: `ShouldScaleInMultiplayer => true` (the amount an enemy receives is scaled by the base
    // `GetScaledAmountForMultiplayer`).
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
}
