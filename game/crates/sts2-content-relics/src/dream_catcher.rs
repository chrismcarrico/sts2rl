// PORT-STATUS: done
//! `DreamCatcher` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DreamCatcher.cs`
//
// Hooks overridden in C#: TryModifyRestSiteHealRewards, ModifyExtraRestSiteHealText
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DreamCatcher : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool TryModifyRestSiteHealRewards(Player player, List<Reward> rewards, bool isMimicked)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         rewards.Add(new CardReward(CardCreationOptions.ForRoom(player, RoomType.Monster), 3, Owner));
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

pub struct DreamCatcher;

// DROPPED(ModifyExtraRestSiteHealText): UI text.
// MP-OK: `LocalContext.IsMe(Owner)` only gates that UI text.

hooks! { impl Hooks<RelicRef> for DreamCatcher {
    fn try_modify_rest_site_heal_rewards(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, _is_mimicked: bool, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        rewards.push(Reward::cards(CardCreationOptions::for_room(cx.g, player, RoomType::Monster), 3));
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for DreamCatcher {}
