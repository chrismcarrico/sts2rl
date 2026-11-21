// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for Driftwood {
    fn try_modify_rewards_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, _room: Option<&RoomInfo>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        // `rewards.OfType<CardReward>()`: top-level card rewards only.
        for item in rewards.iter_mut() {
            if let Reward::Card(c) = item {
                c.can_reroll = true;
            }
        }
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for Driftwood {}
