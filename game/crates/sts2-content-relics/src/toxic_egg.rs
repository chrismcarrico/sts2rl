// PORT-STATUS: stub
//! `ToxicEgg` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ToxicEgg.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate, ModifyMerchantCardCreationResults, TryModifyCardBeingAddedToDeck
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ToxicEgg : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (options.Flags.HasFlag(CardCreationFlags.NoHookUpgrades))
//         {
//             return false;
//         }
//         EggRelicHelper.UpgradeValidCards(cardRewards, CardType.Skill, this);
//         return true;
//     }
//     public override void ModifyMerchantCardCreationResults(Player player, List<CardCreationResult> cards)
//     {
//         if (player == Owner)
//         {
//             EggRelicHelper.UpgradeValidCards(cards, CardType.Skill, this);
//         }
//     }
//     public override bool TryModifyCardBeingAddedToDeck(CardModel card, out CardModel? newCard)
//     {
//         newCard = null;
//         if (card.Owner != Owner)
//         {
//             return false;
//         }
//         if (card.Type != CardType.Skill)
//         {
//             return false;
//         }
//         if (!card.IsUpgradable)
//         {
//             return false;
//         }
//         newCard = Owner.RunState.CloneCard(card);
//         CardCmd.Upgrade(newCard, CardPreviewStyle.None);
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToxicEgg;

impl Hooks<RelicRef> for ToxicEgg {}

impl RelicBehavior for ToxicEgg {
    fn ported(&self) -> bool {
        false
    }
}
