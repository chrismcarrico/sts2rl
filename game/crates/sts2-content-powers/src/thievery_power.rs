// PORT-STATUS: stub
//! `ThieveryPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ThieveryPower.cs`
//
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ThieveryPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(0));
//     public async Task Steal()
//     {
//         if (Target != null && !Target.IsDead && Target.Player.Gold > 0)
//         {
//             int amount = Math.Min(Amount, Target.Player.Gold);
//             await PlayerCmd.LoseGold(amount, Target.Player, GoldLossType.Stolen);
//             DynamicVars.Gold.BaseValue += (decimal)amount;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThieveryPower;

impl Hooks<PowerRef> for ThieveryPower {}

impl PowerBehavior for ThieveryPower {
    fn ported(&self) -> bool {
        false
    }
}
