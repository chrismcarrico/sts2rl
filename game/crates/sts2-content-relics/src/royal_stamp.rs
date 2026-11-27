// PORT-STATUS: done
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
    /// The `Enchantment` StringVar.
    fn text_vars(&self, _g: &Game, _inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        vec![("Enchantment", sts2_core::view::TextVar::Enchantment(EnchantmentId::RoyallyApproved))]
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let royal_stamp = EnchantmentId::RoyallyApproved;
        // MP: `PileType.Deck.GetPile(Owner)`
        let mut list: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| CardCmd::can_enchant(cx.g, royal_stamp, *c)).collect();
        // `list.UnstableShuffle(Owner.RunState.Rng.Niche)`
        cx.rng(Stream::Niche).shuffle(&mut list);
        let sel = CardSelectCmd::from_deck_for_enchantment_cards(cx, cx.owner(_me), &list, royal_stamp, Prefs::enchant(1))?;
        if let Some(&card_model) = sel.first() {
            CardCmd::enchant(cx.g, royal_stamp, card_model, dec!(1));
        }
        Ok(())
    }
}
