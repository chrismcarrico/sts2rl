// PORT-STATUS: stub
//! `BlurPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BlurPower.cs`
//
// Hooks overridden in C#: ShouldClearBlock, AfterPreventingBlockClear, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BlurPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override bool ShouldClearBlock(Creature creature)
//     {
//         if (Owner != creature)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override Task AfterPreventingBlockClear(AbstractModel preventer, Creature creature)
//     {
//         if (this != preventer)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlurPower;

impl Hooks<PowerRef> for BlurPower {}

impl PowerBehavior for BlurPower {
    fn ported(&self) -> bool {
        false
    }
}
