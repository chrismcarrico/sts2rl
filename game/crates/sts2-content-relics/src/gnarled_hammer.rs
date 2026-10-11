// PORT-STATUS: stub
//! `GnarledHammer` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GnarledHammer.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GnarledHammer : RelicModel
// {
//     private const string _sharpAmountKey = "SharpAmount";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new DynamicVar("SharpAmount", 3m)
//     });
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Sharp>(DynamicVars["SharpAmount"].IntValue);
//     public override async Task AfterObtained()
//     {
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 0, DynamicVars.Cards.IntValue)
//         {
//             Cancelable = false,
//             RequireManualConfirmation = true
//         };
//         Sharp canonicalEnchantment = ModelDb.Enchantment<Sharp>();
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(Owner, canonicalEnchantment, DynamicVars["SharpAmount"].IntValue, prefs))
//         {
//             CardCmd.Enchant(canonicalEnchantment.ToMutable(), item, DynamicVars["SharpAmount"].IntValue);
//             CardCmd.Preview(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GnarledHammer;

impl Hooks<RelicRef> for GnarledHammer {}

impl RelicBehavior for GnarledHammer {
    fn ported(&self) -> bool {
        false
    }
}
