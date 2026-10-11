// PORT-STATUS: stub
//! `Shovel` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Shovel.cs`
//
// Hooks overridden in C#: TryModifyRestSiteOptions
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Shovel : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         options.Add(new DigRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Shovel;

impl Hooks<RelicRef> for Shovel {}

impl RelicBehavior for Shovel {
    fn ported(&self) -> bool {
        false
    }
}
