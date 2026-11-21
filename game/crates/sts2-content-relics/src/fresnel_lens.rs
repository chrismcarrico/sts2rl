// PORT-STATUS: done
//! `FresnelLens` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FresnelLens.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate, ModifyMerchantCardCreationResults, TryModifyCardBeingAddedToDeck
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FresnelLens : RelicModel
// {
//     private const string _nimbleAmountKey = "NimbleAmount";
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("NimbleAmount", 2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Nimble>(DynamicVars["NimbleAmount"].IntValue);
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         EnchantValidCards(cardRewards);
//         return true;
//     }
//     public override void ModifyMerchantCardCreationResults(Player player, List<CardCreationResult> cards)
//     {
//         if (player == Owner)
//         {
//             EnchantValidCards(cards);
//         }
//     }
//     public override bool TryModifyCardBeingAddedToDeck(CardModel card, out CardModel? newCard)
//     {
//         newCard = null;
//         if (card.Owner != Owner)
//         {
//             return false;
//         }
//         if (!ModelDb.Enchantment<Nimble>().CanEnchant(card))
//         {
//             return false;
//         }
//         newCard = EnchantCard(card);
//         return true;
//     }
//     private void EnchantValidCards(List<CardCreationResult> options)
//     {
//         Nimble nimble = ModelDb.Enchantment<Nimble>();
//         foreach (CardCreationResult option in options)
//         {
//             CardModel card = option.Card;
//             if (nimble.CanEnchant(card))
//             {
//                 option.ModifyCard(EnchantCard(card), this);
//             }
//         }
//     }
//     private CardModel EnchantCard(CardModel card)
//     {
//         CardModel cardModel = Owner.RunState.CloneCard(card);
//         CardCmd.Enchant<Nimble>(cardModel, DynamicVars["NimbleAmount"].BaseValue);
//         return cardModel;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FresnelLens;

/// `EnchantCard(card)`
fn enchant_card(g: &mut Game, card: CardUid) -> CardUid {
    let copy = run::clone_card(g, card);
    let amount = g.relic_var(RelicId::FresnelLens, Var::NimbleAmount);
    CardCmd::enchant(g, EnchantmentId::Nimble, copy, amount);
    copy
}

/// `EnchantValidCards(options)`
fn enchant_valid_cards(g: &mut Game, options: &mut [CardUid]) {
    for option in options.iter_mut() {
        if CardCmd::can_enchant(g, EnchantmentId::Nimble, *option) {
            *option = enchant_card(g, *option);
        }
    }
}

hooks! { impl Hooks<RelicRef> for FresnelLens {
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, _options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        enchant_valid_cards(cx.g, cards);
        *modified = true;
        Ok(())
    }
    fn modify_merchant_card_creation_results(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>) -> R {
        // MP: `if (player == Owner) EnchantValidCards(cards);`
        if player == cx.owner(me) {
            enchant_valid_cards(cx.g, cards);
        }
        Ok(())
    }
    fn try_modify_card_being_added_to_deck(&self, cx: &mut Cx, me: RelicRef, card: CardUid, replacement: &mut Option<CardUid>) -> R {
        // MP: `if (card.Owner != Owner) return false;`
        if cx.card(card).owner != cx.owner(me) {
            return Ok(());
        }
        if !CardCmd::can_enchant(cx.g, EnchantmentId::Nimble, card) {
            return Ok(());
        }
        *replacement = Some(enchant_card(cx.g, card));
        Ok(())
    }
}}

impl RelicBehavior for FresnelLens {}
