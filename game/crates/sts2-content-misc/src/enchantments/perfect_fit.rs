// PORT-STATUS: stub
//! `PerfectFit` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/PerfectFit.cs`
//
// Hooks overridden in C#: ModifyShuffleOrder
// Other overrides: HasExtraCardText
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class PerfectFit : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     public override void ModifyShuffleOrder(Player player, List<CardModel> cards, bool isInitialShuffle)
//     {
//         if (!isInitialShuffle && cards.Contains(Card))
//         {
//             cards.Remove(Card);
//             cards.Insert(0, Card);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PerfectFit;

impl Hooks<CardUid> for PerfectFit {}

impl EnchantmentBehavior for PerfectFit {
    fn ported(&self) -> bool {
        false
    }
}
