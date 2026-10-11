// PORT-STATUS: stub
//! `MiniatureTent` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MiniatureTent.cs`
//
// Hooks overridden in C#: ShouldDisableRemainingRestSiteOptions
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MiniatureTent : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool ShouldDisableRemainingRestSiteOptions(Player player)
//     {
//         if (player != Owner)
//         {
//             return true;
//         }
//         Flash();
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MiniatureTent;

impl Hooks<RelicRef> for MiniatureTent {}

impl RelicBehavior for MiniatureTent {
    fn ported(&self) -> bool {
        false
    }
}
