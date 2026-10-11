// PORT-STATUS: stub
//! `NutritiousSoup` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NutritiousSoup.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NutritiousSoup : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<TezcatarasEmber>();
//     public override Task AfterObtained()
//     {
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.ToList();
//         foreach (CardModel item in enumerable)
//         {
//             if (item.Rarity == CardRarity.Basic && item.Tags.Contains(CardTag.Strike) && ModelDb.Enchantment<TezcatarasEmber>().CanEnchant(item))
//             {
//                 CardCmd.Enchant<TezcatarasEmber>(item, 1m);
//                 NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(item);
//                 if (nCardEnchantVfx != null)
//                 {
//                     NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//                 }
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NutritiousSoup;

impl Hooks<RelicRef> for NutritiousSoup {}

impl RelicBehavior for NutritiousSoup {
    fn ported(&self) -> bool {
        false
    }
}
