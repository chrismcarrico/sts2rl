// PORT-STATUS: stub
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

impl Hooks<RelicRef> for PaelsWing {}

impl RelicBehavior for PaelsWing {
    fn ported(&self) -> bool {
        false
    }
}
