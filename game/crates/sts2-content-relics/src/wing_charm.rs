// PORT-STATUS: stub
//! `WingCharm` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WingCharm.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WingCharm : RelicModel
// {
//     private const string _swiftAmountKey = "SwiftAmount";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("SwiftAmount", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Swift>(DynamicVars["SwiftAmount"].IntValue);
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         Swift canonicalSwift = ModelDb.Enchantment<Swift>();
//         List<CardCreationResult> list = cardRewards.Where((CardCreationResult r) => canonicalSwift.CanEnchant(r.Card)).ToList();
//         if (list.Count == 0)
//         {
//             return false;
//         }
//         CardCreationResult cardCreationResult = Owner.RunState.Rng.Niche.NextItem(list);
//         if (cardCreationResult == null)
//         {
//             return false;
//         }
//         CardModel card = Owner.RunState.CloneCard(cardCreationResult.Card);
//         CardCmd.Enchant<Swift>(card, DynamicVars["SwiftAmount"].BaseValue);
//         cardCreationResult.ModifyCard(card, this);
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WingCharm;

impl Hooks<RelicRef> for WingCharm {}

impl RelicBehavior for WingCharm {
    fn ported(&self) -> bool {
        false
    }
}
