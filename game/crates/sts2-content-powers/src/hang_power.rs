// PORT-STATUS: stub
//! `HangPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HangPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HangPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Hang>());
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!(cardSource is Hang))
//         {
//             return 1m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HangPower;

impl Hooks<PowerRef> for HangPower {}

impl PowerBehavior for HangPower {
    fn ported(&self) -> bool {
        false
    }
}
