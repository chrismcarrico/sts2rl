// PORT-STATUS: stub
//! `BowlerHat` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BowlerHat.cs`
//
// Hooks overridden in C#: ModifyGoldGained, AfterModifyingGoldGained
// Other overrides: Rarity, IsAllowedInShops, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BowlerHat : RelicModel
// {
//     private const string _goldIncreaseKey = "GoldIncrease";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool IsAllowedInShops => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("GoldIncrease", 1.25m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override decimal ModifyGoldGained(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount * DynamicVars["GoldIncrease"].BaseValue;
//     }
//     public override Task AfterModifyingGoldGained(Player player, decimal amount)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BowlerHat;

impl Hooks<RelicRef> for BowlerHat {}

impl RelicBehavior for BowlerHat {
    fn ported(&self) -> bool {
        false
    }
}
