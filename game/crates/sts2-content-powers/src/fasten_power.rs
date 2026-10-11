// PORT-STATUS: stub
//! `FastenPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FastenPower.cs`
//
// Hooks overridden in C#: ModifyBlockAdditive, AfterModifyingBlockAmount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public class FastenPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockAdditive(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (Owner != target)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredCardOrMonsterMoveBlock())
//         {
//             return 0m;
//         }
//         if (cardSource != null && !cardSource.Tags.Contains(CardTag.Defend))
//         {
//             return 0m;
//         }
//         return Amount;
//     }
//     public override Task AfterModifyingBlockAmount(decimal modifiedBlock, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FastenPower;

impl Hooks<PowerRef> for FastenPower {}

impl PowerBehavior for FastenPower {
    fn ported(&self) -> bool {
        false
    }
}
