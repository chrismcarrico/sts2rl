// PORT-STATUS: done
//! `Glitter` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Glitter.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Glitter : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Glam>();
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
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
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Glitter;

hooks! { impl Hooks<RelicRef> for Glitter {
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, _options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        for card in cards.iter_mut() {
            if CardCmd::can_enchant(cx.g, EnchantmentId::Glam, *card) {
                let card2 = run::clone_card(cx.g, *card);
                CardCmd::enchant(cx.g, EnchantmentId::Glam, card2, Dec::ONE);
                *card = card2;
            }
        }
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for Glitter {}
