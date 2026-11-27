// PORT-STATUS: done
//! `Cauldron` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Cauldron.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Cauldron : RelicModel
// {
//     private const string _potionsKey = "Potions";
//     private static readonly PotionModel[] _testPotions = new PotionModel[5]
//     {
//         ModelDb.Potion<FlexPotion>(),
//         ModelDb.Potion<WeakPotion>(),
//         ModelDb.Potion<VulnerablePotion>(),
//         ModelDb.Potion<StrengthPotion>(),
//         ModelDb.Potion<DexterityPotion>()
//     };
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Potions", 5m));
//     public override async Task AfterObtained()
//     {
//         await RewardsCmd.OfferCustom(Owner, GenerateRewards());
//     }
//     private List<Reward> GenerateRewards()
//     {
//         int intValue = DynamicVars["Potions"].IntValue;
//         List<Reward> list = new List<Reward>();
//         if (TestMode.IsOn)
//         {
//             for (int i = 0; i < intValue; i++)
//             {
//                 list.Add(new PotionReward(_testPotions[i % intValue].ToMutable(), Owner));
//             }
//         }
//         else
//         {
//             for (int j = 0; j < intValue; j++)
//             {
//                 list.Add(new PotionReward(Owner));
//             }
//         }
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Cauldron;

impl Hooks<RelicRef> for Cauldron {}

impl RelicBehavior for Cauldron {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // GenerateRewards(): the `TestMode.IsOff` branch.
        let n = cx.relic_var(RelicId::Cauldron, Var::Potions).trunc_i32();
        let mut list = Vec::new();
        for _ in 0..n {
            list.push(Reward::random_potion());
        }
        rewards::offer_custom(cx, cx.owner(_me), list)
    }
}
