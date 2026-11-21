// PORT-STATUS: done
//! `SilkenTress` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SilkenTress.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate, AfterModifyingCardRewardOptions
// Other overrides: IsUsedUp, Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SilkenTress : RelicModel
// {
//     private bool _isUsed;
//     public override bool IsUsedUp => IsUsed;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Glam>();
//     [SavedProperty]
//     private bool IsUsed
//     {
//         get
//         {
//             return _isUsed;
//         }
//         set
//         {
//             AssertMutable();
//             _isUsed = value;
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.LoseGold(Owner.Gold, Owner);
//     }
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (!options.Flags.HasFlag(CardCreationFlags.IsCardReward))
//         {
//             return false;
//         }
//         if (IsUsed)
//         {
//             return false;
//         }
//         Glam glam = ModelDb.Enchantment<Glam>();
//         foreach (CardCreationResult cardReward in cardRewards)
//         {
//             CardModel card = cardReward.Card;
//             if (glam.CanEnchant(card))
//             {
//                 CardModel card2 = Owner.RunState.CloneCard(card);
//                 CardCmd.Enchant<Glam>(card2, 1m);
//                 cardReward.ModifyCard(card2, this);
//             }
//         }
//         return true;
//     }
//     public override Task AfterModifyingCardRewardOptions()
//     {
//         if (IsUsed)
//         {
//             return Task.CompletedTask;
//         }
//         IsUsed = true;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SilkenTress;

/// `IsUsed` (`[SavedProperty]`)
const IS_USED: usize = 0;

hooks! { impl Hooks<RelicRef> for SilkenTress {
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if !options.flags.contains(CardCreationFlags::IS_CARD_REWARD) {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[IS_USED] != 0 {
            return Ok(());
        }
        for card_reward in cards.iter_mut() {
            let card = *card_reward;
            if CardCmd::can_enchant(cx.g, EnchantmentId::Glam, card) {
                let card2 = run::clone_card(cx.g, card);
                CardCmd::enchant(cx.g, EnchantmentId::Glam, card2, Dec::ONE);
                // `cardReward.ModifyCard(card2, this)`
                *card_reward = card2;
            }
        }
        *modified = true;
        Ok(())
    }
    fn after_modifying_card_reward_options(&self, cx: &mut Cx, me: RelicRef) -> R {
        if cx.relic(me).unwrap().state[IS_USED] != 0 {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[IS_USED] = 1;
        Ok(())
    }
}}

impl RelicBehavior for SilkenTress {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `PlayerCmd.LoseGold(Owner.Gold, Owner)`
        let gold = cx.player(cx.owner(_me)).gold;
        PlayerCmd::lose_gold(cx, cx.owner(_me), Dec::from_i32(gold))
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        g.relic(me).unwrap().state[IS_USED] != 0
    }
}
