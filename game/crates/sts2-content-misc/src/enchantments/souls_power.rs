// PORT-STATUS: done
//! `SoulsPower` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/SoulsPower.cs`
//
// Other overrides: CanEnchant, OnEnchant
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class SoulsPower : EnchantmentModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override bool CanEnchant(CardModel card)
//     {
//         if (!base.CanEnchant(card))
//         {
//             return false;
//         }
//         if (!card.GetKeywordsWithSources(KeywordSources.Local).Contains(CardKeyword.Exhaust))
//         {
//             return false;
//         }
//         return true;
//     }
//     protected override void OnEnchant()
//     {
//         CardCmd.RemoveKeyword(Card, CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SoulsPower;

impl Hooks<CardUid> for SoulsPower {}

impl EnchantmentBehavior for SoulsPower {
    fn can_enchant(&self, g: &Game, card: CardUid) -> bool {
        // `card.GetKeywordsWithSources(KeywordSources.Local).Contains(CardKeyword.Exhaust)`
        g.card(card).keywords.contains(Keywords::EXHAUST)
    }

    fn on_enchant(&self, g: &mut Game, card: CardUid) {
        CardCmd::remove_keyword(g, card, Keywords::EXHAUST);
    }
}
