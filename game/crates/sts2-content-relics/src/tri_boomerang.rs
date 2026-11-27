// PORT-STATUS: done
//! `TriBoomerang` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TriBoomerang.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TriBoomerang : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Instinct>();
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner, enchantment: ModelDb.Enchantment<Instinct>(), amount: 1))
//         {
//             CardCmd.Enchant<Instinct>(item, 1m);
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

pub struct TriBoomerang;

impl Hooks<RelicRef> for TriBoomerang {}

impl RelicBehavior for TriBoomerang {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::TriBoomerang, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_enchantment(cx, cx.owner(_me), EnchantmentId::Instinct, None, Prefs::enchant(n))?;
        for item in list {
            CardCmd::enchant(cx.g, EnchantmentId::Instinct, item, Dec::ONE);
        }
        Ok(())
    }
}
