// PORT-STATUS: stub
//! `BeautifulBracelet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BeautifulBracelet.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BeautifulBracelet : RelicModel
// {
//     private const string _swiftKey = "Swift";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new DynamicVar("Swift", 3m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Swift>(DynamicVars["Swift"].IntValue);
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner, enchantment: ModelDb.Enchantment<Swift>(), amount: DynamicVars["Swift"].IntValue))
//         {
//             CardCmd.Enchant<Swift>(item, 3m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(item);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeautifulBracelet;

impl Hooks<RelicRef> for BeautifulBracelet {}

impl RelicBehavior for BeautifulBracelet {
    fn ported(&self) -> bool {
        false
    }
}
