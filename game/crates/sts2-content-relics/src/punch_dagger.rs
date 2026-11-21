// PORT-STATUS: done
//! `PunchDagger` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PunchDagger.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PunchDagger : RelicModel
// {
//     private const string _momentumKey = "Momentum";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Momentum", 5m));
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Momentum>(DynamicVars["Momentum"].IntValue);
//     public override async Task AfterObtained()
//     {
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1);
//         Momentum canonicalMomentum = ModelDb.Enchantment<Momentum>();
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(Owner, canonicalMomentum, DynamicVars["Momentum"].IntValue, prefs))
//         {
//             CardCmd.Enchant(canonicalMomentum.ToMutable(), item, DynamicVars["Momentum"].IntValue);
//             CardCmd.Preview(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PunchDagger;

impl Hooks<RelicRef> for PunchDagger {}

impl RelicBehavior for PunchDagger {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let prefs = Prefs::enchant(1);
        let amount = Dec::from_i32(cx.relic_var(RelicId::PunchDagger, Var::Momentum).trunc_i32());
        let sel = CardSelectCmd::from_deck_for_enchantment(cx, cx.owner(_me), EnchantmentId::Momentum, None, prefs)?;
        for item in sel {
            CardCmd::enchant(cx.g, EnchantmentId::Momentum, item, amount);
        }
        Ok(())
    }
}
