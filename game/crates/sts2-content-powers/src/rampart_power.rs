// PORT-STATUS: done
//! `RampartPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RampartPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RampartPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (side != CombatSide.Player || CombatManager.Instance.PlayersTakingExtraTurn.Count > 0)
//         {
//             return;
//         }
//         IEnumerable<Creature> enumerable = CombatState.Enemies.Where((Creature c) => c.Monster is TurretOperator);
//         foreach (Creature item in enumerable)
//         {
//             await CreatureCmd.GainBlock(item, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RampartPower;

hooks! { impl Hooks<PowerRef> for RampartPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        // CombatManager.Instance.PlayersTakingExtraTurn.Count > 0
        if side != CombatSide::Player || cx.combat().taking_extra_turn {
            return Ok(());
        }
        let enumerable: Vec<CreatureId> = cx.enemies().into_iter().filter(|c| cx.creature(*c).monster_id() == Some(MonsterId::TurretOperator)).collect();
        for item in enumerable {
            let amount = cx.power(me).amount;
            CreatureCmd::gain_block(cx, item, Dec::from_i32(amount), ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` override (listed in "Other overrides") is ported here.
impl PowerBehavior for RampartPower {
    // MP: `ShouldScaleInMultiplayer => true` (the amount an enemy receives is scaled by the base
    // `GetScaledAmountForMultiplayer`).
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
}
