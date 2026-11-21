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


pub struct Shovel;

hooks! { impl Hooks<RelicRef> for Shovel {
    fn try_modify_rest_site_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        options.push(RestOption::Dig);
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for Shovel {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
