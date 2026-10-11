// PORT-STATUS: stub
//! `PaelsClaw` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsClaw.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsClaw : RelicModel
// {
//     public const int cardsCount = 3;
//     private const int _enchantmentAmount = 2;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new StringVar("EnchantmentName", ModelDb.Enchantment<Goopy>().Title.GetFormattedText())
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Goopy>(2);
//     public override Task AfterObtained()
//     {
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.ToList();
//         foreach (CardModel item in enumerable)
//         {
//             if (ModelDb.Enchantment<Goopy>().CanEnchant(item))
//             {
//                 CardCmd.Enchant<Goopy>(item, 1m);
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(NCardEnchantVfx.Create(item));
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsClaw;

impl Hooks<RelicRef> for PaelsClaw {}

impl RelicBehavior for PaelsClaw {
    fn ported(&self) -> bool {
        false
    }
}
