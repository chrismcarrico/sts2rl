// PORT-STATUS: done
//! `TinyMailbox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TinyMailbox.cs`
//
// Hooks overridden in C#: TryModifyRestSiteHealRewards, ModifyExtraRestSiteHealText
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TinyMailbox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool TryModifyRestSiteHealRewards(Player player, List<Reward> rewards, bool isMimicked)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         rewards.Add(new PotionReward(player));
//         rewards.Add(new PotionReward(player));
//         Flash();
//         return true;
//     }
//     public override IReadOnlyList<LocString> ModifyExtraRestSiteHealText(Player player, IReadOnlyList<LocString> currentExtraText)
//     {
//         if (!LocalContext.IsMe(Owner))
//         {
//             return currentExtraText;
//         }
//         int num = 0;
//         LocString[] array = new LocString[1 + currentExtraText.Count];
//         foreach (LocString item in currentExtraText)
//         {
//             array[num] = item;
//             num++;
//         }
//         array[num] = AdditionalRestSiteHealText;
//         return new _003C_003Ez__ReadOnlyArray<LocString>(array);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TinyMailbox;

hooks! { impl Hooks<RelicRef> for TinyMailbox {
    fn try_modify_rest_site_heal_rewards(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, _is_mimicked: bool, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        rewards.push(Reward::random_potion());
        rewards.push(Reward::random_potion());
        *modified = true;
        Ok(())
    }
    // DROPPED(ModifyExtraRestSiteHealText): rest-site button text.
    // MP-OK: its `LocalContext.IsMe(Owner)` check is part of that dropped text.
}}

impl RelicBehavior for TinyMailbox {}
