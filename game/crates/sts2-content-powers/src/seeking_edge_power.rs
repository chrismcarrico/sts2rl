// PORT-STATUS: stub
//! `SeekingEdgePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SeekingEdgePower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SeekingEdgePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SeekingEdgePower;

impl Hooks<PowerRef> for SeekingEdgePower {}

impl PowerBehavior for SeekingEdgePower {
    fn ported(&self) -> bool {
        false
    }
}
