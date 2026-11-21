// PORT-STATUS: done
//! `Kifuda` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Kifuda.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Kifuda : RelicModel
// {
//     private const int _adroitAmount = 3;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Adroit>(3);
//     public override async Task AfterObtained()
//     {
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 0, DynamicVars.Cards.IntValue)
//         {
//             Cancelable = false,
//             RequireManualConfirmation = true
//         };
//         Adroit canonicalEnchantment = ModelDb.Enchantment<Adroit>();
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(Owner, canonicalEnchantment, 3, prefs))
//         {
//             CardCmd.Enchant(canonicalEnchantment.ToMutable(), item, 3m);
//             CardCmd.Preview(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Kifuda;

impl Hooks<RelicRef> for Kifuda {}

impl RelicBehavior for Kifuda {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // `Cancelable = false, RequireManualConfirmation = true`
        let prefs = Prefs::range(Prompt::Enchant, 0, cx.relic_var(RelicId::Kifuda, Var::Cards).trunc_i32()).with_manual_confirmation();
        let amount = dec!(3) /* _adroitAmount */;
        let sel = CardSelectCmd::from_deck_for_enchantment(cx, cx.owner(_me), EnchantmentId::Adroit, None, prefs)?;
        for item in sel {
            CardCmd::enchant(cx.g, EnchantmentId::Adroit, item, amount);
        }
        Ok(())
    }
}
