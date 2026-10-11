// PORT-STATUS: stub
//! `BlockNextTurnPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BlockNextTurnPower.cs`
//
// Hooks overridden in C#: AfterBlockCleared
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BlockNextTurnPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterBlockCleared(Creature creature)
//     {
//         if (creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlockNextTurnPower;

impl Hooks<PowerRef> for BlockNextTurnPower {}

impl PowerBehavior for BlockNextTurnPower {
    fn ported(&self) -> bool {
        false
    }
}
