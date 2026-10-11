// PORT-STATUS: stub
//! `TungstenRod` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TungstenRod.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterModifyingHpLostAfterOsty
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TungstenRod : RelicModel
// {
//     private const string _hpLossReductionKey = "HpLossReduction";
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("HpLossReduction", 1m));
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner.Creature)
//         {
//             return amount;
//         }
//         return Math.Max(0m, amount - DynamicVars["HpLossReduction"].BaseValue);
//     }
//     public override Task AfterModifyingHpLostAfterOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TungstenRod;

impl Hooks<RelicRef> for TungstenRod {}

impl RelicBehavior for TungstenRod {
    fn ported(&self) -> bool {
        false
    }
}
