// PORT-STATUS: stub
//! `TheCourier` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TheCourier.cs`
//
// Hooks overridden in C#: ModifyMerchantPrice, ShouldRefillMerchantEntry
// Other overrides: Rarity, IsAllowedInShops
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TheCourier : RelicModel
// {
//     private const string _discountKey = "Discount";
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsAllowedInShops => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Discount", 20m));
//     public override decimal ModifyMerchantPrice(Player player, MerchantEntry entry, decimal originalPrice)
//     {
//         if (player != Owner)
//         {
//             return originalPrice;
//         }
//         return originalPrice * (1m - DynamicVars["Discount"].BaseValue / 100m);
//     }
//     public override bool ShouldRefillMerchantEntry(MerchantEntry entry, Player player)
//     {
//         return player == Owner;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheCourier;

impl Hooks<RelicRef> for TheCourier {}

impl RelicBehavior for TheCourier {
    fn ported(&self) -> bool {
        false
    }
}
