// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for PaelsGrowth {
    fn try_modify_rest_site_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        options.push(RestOption::Clone);
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for PaelsGrowth {
    /// The `EnchantmentName` StringVar.
    fn text_vars(&self, _g: &Game, _inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        vec![("EnchantmentName", sts2_core::view::TextVar::Enchantment(EnchantmentId::Clone))]
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let list = CardSelectCmd::from_deck_for_enchantment(cx, cx.owner(_me), EnchantmentId::Clone, None, Prefs::enchant(1))?;
        for item in list {
            CardCmd::enchant(cx.g, EnchantmentId::Clone, item, Dec::from_i32(4));
        }
        Ok(())
    }
}
