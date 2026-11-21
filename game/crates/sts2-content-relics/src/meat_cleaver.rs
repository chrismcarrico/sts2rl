// PORT-STATUS: done
//! `MeatCleaver` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MeatCleaver.cs`
//
// Hooks overridden in C#: TryModifyRestSiteOptions
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MeatCleaver : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Cook));
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         options.Add(new CookRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MeatCleaver;

hooks! { impl Hooks<RelicRef> for MeatCleaver {
    fn try_modify_rest_site_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        options.push(RestOption::Cook);
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for MeatCleaver {}
