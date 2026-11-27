// PORT-STATUS: done
//! `PaelsWing` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsWing.cs`
//
// Hooks overridden in C#: TryModifyCardRewardAlternatives
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsWing : RelicModel
// {
//     public const string sacrificeAlternativeKey = "SACRIFICE";
//     private const string _sacrificesKey = "Sacrifices";
//     private bool _isActivating;
//     private int _rewardsSacrificed;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return RewardsSacrificed % DynamicVars["Sacrifices"].IntValue;
//             }
//             return DynamicVars["Sacrifices"].IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Sacrifices", 2m));
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public int RewardsSacrificed
//     {
//         get
//         {
//             return _rewardsSacrificed;
//         }
//         set
//         {
//             AssertMutable();
//             _rewardsSacrificed = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override bool TryModifyCardRewardAlternatives(Player player, CardReward cardReward, List<CardRewardAlternative> alternatives)
//     {
//         if (Owner != player)
//         {
//             return false;
//         }
//         alternatives.Add(new CardRewardAlternative("SACRIFICE", OnSacrifice, PostAlternateCardRewardAction.EndSelectionAndCompleteReward));
//         return true;
//     }
//     public async Task OnSacrifice()
//     {
//         RewardsSacrificed++;
//         Flash();
//         if (RewardsSacrificed % DynamicVars["Sacrifices"].IntValue == 0)
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//             await RelicCmd.Obtain(RelicFactory.PullNextRelicFromFront(Owner).ToMutable(), Owner);
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsWing;

/// `RewardsSacrificed` (`[SavedProperty]`)
const REWARDS_SACRIFICED: usize = 0;

// DROPPED: `IsActivating` / `DoActivateVisuals` (counter display only).

hooks! { impl Hooks<RelicRef> for PaelsWing {
    fn try_modify_card_reward_alternatives(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, _reward: &CardReward, alternatives: &mut Vec<CardRewardAlt>, modified: &mut bool) -> R {
        // MP: `if (Owner != player) return false;`
        if cx.owner(me) != player {
            return Ok(());
        }
        // `new CardRewardAlternative("SACRIFICE", OnSacrifice, PostAlternateCardRewardAction.EndSelectionAndCompleteReward)`
        alternatives.push(CardRewardAlt::Custom { owner: RelicId::PaelsWing, completes_reward: true, ends_selection: true });
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for PaelsWing {
    /// `OnSacrifice()`
    fn on_card_reward_alternative(&self, cx: &mut Cx, _reward: &mut CardReward) -> R {
        // MP-APPROX: `on_card_reward_alternative` does not receive the choosing player or the relic that
        // added the alternative; the first player holding a PaelsWing is taken (exact unless two
        // players hold one). See port/core_requests/mp-relics-b.md.
        let me = cx.player_ids().find_map(|p| cx.get_relic_of(p, RelicId::PaelsWing)).expect("PaelsWing owner");
        let owner = cx.owner(me);
        cx.relic_mut(me).unwrap().state[REWARDS_SACRIFICED] += 1;
        let sacrifices = cx.relic_var(RelicId::PaelsWing, Var::Sacrifices).trunc_i32();
        if cx.relic(me).unwrap().state[REWARDS_SACRIFICED] % sacrifices == 0 {
            // MP: `RelicCmd.Obtain(RelicFactory.PullNextRelicFromFront(Owner), Owner)`
            let relic = relic_bag::pull_next_relic_from_front(cx.g, owner);
            RelicCmd::obtain(cx, owner, relic)?;
        }
        Ok(())
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[REWARDS_SACRIFICED] % g.relic_var(RelicId::PaelsWing, Var::Sacrifices).trunc_i32())
    }
}
