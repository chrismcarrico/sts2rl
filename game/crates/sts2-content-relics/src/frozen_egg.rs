// PORT-STATUS: done
//! `FrozenEgg` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FrozenEgg.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate, ModifyMerchantCardCreationResults, TryModifyCardBeingAddedToDeck
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FrozenEgg : RelicModel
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
//         EggRelicHelper.UpgradeValidCards(cardRewards, CardType.Power, this);
//         return true;
//     }
//     public override void ModifyMerchantCardCreationResults(Player player, List<CardCreationResult> cards)
//     {
//         if (player == Owner)
//         {
//             EggRelicHelper.UpgradeValidCards(cards, CardType.Power, this);
//         }
//     }
//     public override bool TryModifyCardBeingAddedToDeck(CardModel card, out CardModel? newCard)
//     {
//         newCard = null;
//         if (card.Owner != Owner)
//         {
//             return false;
//         }
//         if (card.Type != CardType.Power)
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

use crate::helpers_relics_run as helpers;

pub struct FrozenEgg;

hooks! { impl Hooks<RelicRef> for FrozenEgg {
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if options.flags.contains(CardCreationFlags::NO_HOOK_UPGRADES) {
            return Ok(());
        }
        helpers::upgrade_valid_cards(cx.g, cards, CardType::Power);
        *modified = true;
        Ok(())
    }
    fn modify_merchant_card_creation_results(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>) -> R {
        // MP: `if (player == Owner) { ... }`
        if player != cx.owner(me) {
            return Ok(());
        }
        helpers::upgrade_valid_cards(cx.g, cards, CardType::Power);
        Ok(())
    }
    fn try_modify_card_being_added_to_deck(&self, cx: &mut Cx, me: RelicRef, card: CardUid, replacement: &mut Option<CardUid>) -> R {
        // MP: `if (card.Owner != Owner) return false;`
        if cx.card(card).owner != cx.owner(me) {
            return Ok(());
        }
        helpers::egg_modify_card_being_added(cx.g, card, CardType::Power, false, replacement);
        Ok(())
    }
}}

impl RelicBehavior for FrozenEgg {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
