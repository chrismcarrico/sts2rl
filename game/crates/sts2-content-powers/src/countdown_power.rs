// PORT-STATUS: stub
//! `CountdownPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CountdownPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CountdownPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             Creature creature = Owner.Player.RunState.Rng.CombatTargets.NextItem(CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 await PowerCmd.Apply<DoomPower>(new ThrowingPlayerChoiceContext(), creature, Amount, Owner, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CountdownPower;

impl Hooks<PowerRef> for CountdownPower {}

impl PowerBehavior for CountdownPower {
    fn ported(&self) -> bool {
        false
    }
}
