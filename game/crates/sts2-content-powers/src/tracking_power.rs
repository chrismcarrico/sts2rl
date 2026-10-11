// PORT-STATUS: stub
//! `TrackingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TrackingPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TrackingPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (dealer != Owner && !Owner.Pets.Contains(dealer))
//         {
//             return 1m;
//         }
//         if (target == null || !target.HasPower<WeakPower>())
//         {
//             return 1m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TrackingPower;

impl Hooks<PowerRef> for TrackingPower {}

impl PowerBehavior for TrackingPower {
    fn ported(&self) -> bool {
        false
    }
}
