// PORT-STATUS: stub
//! `Driftwood` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Driftwood.cs`
//
// Hooks overridden in C#: TryModifyRewardsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public class Driftwood : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool TryModifyRewardsLate(Player player, List<Reward> rewards, AbstractRoom? room)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         foreach (CardReward item in rewards.OfType<CardReward>())
//         {
//             item.CanReroll = true;
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Driftwood;

impl Hooks<RelicRef> for Driftwood {}

impl RelicBehavior for Driftwood {
    fn ported(&self) -> bool {
        false
    }
}
