// PORT-STATUS: stub
//! `ToricToughnessPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ToricToughnessPower.cs`
//
// Hooks overridden in C#: AfterBlockCleared
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ToricToughnessPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(0m, ValueProp.Unpowered));
//     public void SetBlock(decimal block)
//     {
//         AssertMutable();
//         DynamicVars.Block.BaseValue = block;
//     }
//     public override async Task AfterBlockCleared(Creature creature)
//     {
//         if (creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, DynamicVars.Block, null);
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToricToughnessPower;

impl Hooks<PowerRef> for ToricToughnessPower {}

impl PowerBehavior for ToricToughnessPower {
    fn ported(&self) -> bool {
        false
    }
}
