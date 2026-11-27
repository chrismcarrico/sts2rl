// PORT-STATUS: done
//! `ElectricShrymp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ElectricShrymp.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ElectricShrymp : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Imbued>();
//     public override async Task AfterObtained()
//     {
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1);
//         Imbued canonicalMomentum = ModelDb.Enchantment<Imbued>();
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(Owner, canonicalMomentum, 1, prefs))
//         {
//             CardCmd.Enchant(canonicalMomentum.ToMutable(), item, 1m);
//             CardCmd.Preview(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ElectricShrymp;

impl Hooks<RelicRef> for ElectricShrymp {}

impl RelicBehavior for ElectricShrymp {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let list = CardSelectCmd::from_deck_for_enchantment(cx, cx.owner(_me), EnchantmentId::Imbued, None, Prefs::enchant(1))?;
        for item in list {
            CardCmd::enchant(cx.g, EnchantmentId::Imbued, item, Dec::ONE);
        }
        Ok(())
    }
}
