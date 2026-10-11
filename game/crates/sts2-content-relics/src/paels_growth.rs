// PORT-STATUS: stub
//! `PaelsGrowth` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsGrowth.cs`
//
// Hooks overridden in C#: TryModifyRestSiteOptions
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsGrowth : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("EnchantmentName", ModelDb.Enchantment<Clone>().Title.GetFormattedText()));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Clone>();
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1), player: Owner, enchantment: ModelDb.Enchantment<Clone>(), amount: 1))
//         {
//             CardCmd.Enchant<Clone>(item, 4m);
//             CardCmd.Preview(item);
//         }
//     }
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         options.Add(new CloneRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsGrowth;

impl Hooks<RelicRef> for PaelsGrowth {}

impl RelicBehavior for PaelsGrowth {
    fn ported(&self) -> bool {
        false
    }
}
