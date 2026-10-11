// PORT-STATUS: stub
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

impl Hooks<RelicRef> for FresnelLens {}

impl RelicBehavior for FresnelLens {
    fn ported(&self) -> bool {
        false
    }
}
