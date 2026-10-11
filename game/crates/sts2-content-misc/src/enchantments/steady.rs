// PORT-STATUS: done
//! `Steady` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Steady.cs`
//
// Other overrides: OnEnchant
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Steady : EnchantmentModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     protected override void OnEnchant()
//     {
//         Card.AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Steady;

impl Hooks<CardUid> for Steady {}

impl EnchantmentBehavior for Steady {
    fn on_enchant(&self, g: &mut Game, card: CardUid) {
        g.card_mut(card).add_keyword(Keywords::RETAIN);
    }
}
