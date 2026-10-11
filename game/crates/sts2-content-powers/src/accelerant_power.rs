// PORT-STATUS: done
//! `AccelerantPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AccelerantPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AccelerantPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// No hooks: `PoisonPower.TriggerCount` reads this power's amount.

pub struct AccelerantPower;

impl Hooks<PowerRef> for AccelerantPower {}

impl PowerBehavior for AccelerantPower {}
