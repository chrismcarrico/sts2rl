// PORT-STATUS: stub
//! `SneckoSkull` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SneckoSkull.cs`
//
// Hooks overridden in C#: ModifyPowerAmountGivenAdditive, AfterModifyingPowerAmountGiven
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SneckoSkull : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(1m));
//     public override decimal ModifyPowerAmountGivenAdditive(PowerModel power, Creature giver, decimal amount, Creature? target, CardModel? cardSource)
//     {
//         if (!(power is PoisonPower))
//         {
//             return 0m;
//         }
//         if (giver != Owner.Creature)
//         {
//             return 0m;
//         }
//         return DynamicVars.Poison.BaseValue;
//     }
//     public override Task AfterModifyingPowerAmountGiven(PowerModel power)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SneckoSkull;

impl Hooks<RelicRef> for SneckoSkull {}

impl RelicBehavior for SneckoSkull {
    fn ported(&self) -> bool {
        false
    }
}
