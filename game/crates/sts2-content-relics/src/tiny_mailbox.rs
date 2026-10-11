// PORT-STATUS: stub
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

impl Hooks<RelicRef> for TinyMailbox {}

impl RelicBehavior for TinyMailbox {
    fn ported(&self) -> bool {
        false
    }
}
