// PORT-STATUS: done
//! `CrueltyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CrueltyPower.cs`
//
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CrueltyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public decimal ModifyVulnerableMultiplier(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner)
//         {
//             return amount;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return amount;
//         }
//         return amount + (decimal)Amount / 100m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrueltyPower;

// No hooks. `ModifyVulnerableMultiplier` is called by `VulnerablePower` and lives in
// `sts2_core::shared::multipliers::cruelty_vulnerable`.
impl Hooks<PowerRef> for CrueltyPower {}

impl PowerBehavior for CrueltyPower {}
