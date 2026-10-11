// PORT-STATUS: stub
//! `RoyalStamp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RoyalStamp.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RoyalStamp : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(1),
//         new StringVar("Enchantment", ModelDb.Enchantment<RoyallyApproved>().Title.GetFormattedText())
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<RoyallyApproved>();
//     public override async Task AfterObtained()
//     {
//         EnchantmentModel royalStamp = ModelDb.Enchantment<RoyallyApproved>();
//         List<CardModel> list = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => royalStamp.CanEnchant(c)).ToList();
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1), cards: list.UnstableShuffle(Owner.RunState.Rng.Niche).ToList(), enchantment: royalStamp, amount: 1)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<RoyallyApproved>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoyalStamp;

impl Hooks<RelicRef> for RoyalStamp {}

impl RelicBehavior for RoyalStamp {
    fn ported(&self) -> bool {
        false
    }
}
