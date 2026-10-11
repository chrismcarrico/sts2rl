// PORT-STATUS: done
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

use crate::helpers_relics_run as helpers;

pub struct Shovel;

hooks! { impl Hooks<RelicRef> for Shovel {
    fn try_modify_rest_site_options(&self, _cx: &mut Cx, _me: RelicRef, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        options.push(RestOption::Dig);
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for Shovel {
    fn is_allowed(&self, g: &Game) -> bool {
        helpers::is_before_act3_treasure_chest(g)
    }
}
