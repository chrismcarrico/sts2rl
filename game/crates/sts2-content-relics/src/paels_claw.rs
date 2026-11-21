// PORT-STATUS: done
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
    /// The `EnchantmentName` StringVar.
    fn text_vars(&self, _g: &Game, _inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        vec![("EnchantmentName", sts2_core::view::TextVar::Enchantment(EnchantmentId::Goopy))]
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // As in C#: every enchantable deck card is enchanted (`cardsCount`/the Cards var are not read here).
        // MP: `Owner` is the relic holder, not the first player
        let enumerable: Vec<CardUid> = cx.player(cx.owner(_me)).deck.clone();
        for item in enumerable {
            if CardCmd::can_enchant(cx.g, EnchantmentId::Goopy, item) {
                CardCmd::enchant(cx.g, EnchantmentId::Goopy, item, Dec::ONE);
            }
        }
        Ok(())
    }
}
