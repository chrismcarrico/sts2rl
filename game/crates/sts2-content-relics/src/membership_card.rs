// PORT-STATUS: done
//! `MembershipCard` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MembershipCard.cs`
//
// Hooks overridden in C#: ModifyMerchantPrice
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MembershipCard : RelicModel
// {
//     private const string _discountKey = "Discount";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Discount", 50m));
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override decimal ModifyMerchantPrice(Player player, MerchantEntry entry, decimal originalPrice)
//     {
//         if (player != Owner)
//         {
//             return originalPrice;
//         }
//         if (!LocalContext.IsMe(Owner))
//         {
//             return originalPrice;
//         }
//         return originalPrice * (DynamicVars["Discount"].BaseValue / 100m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MembershipCard;

hooks! { impl Hooks<RelicRef> for MembershipCard {
    fn modify_merchant_price(&self, g: &Game, _me: RelicRef, _player: PlayerId, _entry: &ShopEntryInfo, cost: Dec) -> Dec {
        cost * (g.relic_var(RelicId::MembershipCard, Var::Discount) / dec!(100))
    }
}}

impl RelicBehavior for MembershipCard {}
