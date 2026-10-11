// PORT-STATUS: stub
//! `SmallCapsule` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SmallCapsule.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SmallCapsule : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task AfterObtained()
//     {
//         await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//         {
//             new RelicReward(Owner)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SmallCapsule;

impl Hooks<RelicRef> for SmallCapsule {}

impl RelicBehavior for SmallCapsule {
    fn ported(&self) -> bool {
        false
    }
}
