// PORT-STATUS: stub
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

impl Hooks<PowerRef> for RampartPower {}

impl PowerBehavior for RampartPower {
    fn ported(&self) -> bool {
        false
    }
}
