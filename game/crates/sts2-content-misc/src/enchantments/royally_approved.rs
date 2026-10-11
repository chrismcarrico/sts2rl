// PORT-STATUS: done
//! `RoyallyApproved` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/RoyallyApproved.cs`
//
// Other overrides: CanEnchantCardType, OnEnchant
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class RoyallyApproved : EnchantmentModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Innate),
//         HoverTipFactory.FromKeyword(CardKeyword.Retain)
//     });
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         if ((uint)(cardType - 1) <= 1u)
//         {
//             return true;
//         }
//         return false;
//     }
//     protected override void OnEnchant()
//     {
//         Card.AddKeyword(CardKeyword.Innate);
//         Card.AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoyallyApproved;

impl Hooks<CardUid> for RoyallyApproved {}

impl EnchantmentBehavior for RoyallyApproved {
    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        // `(uint)(cardType - 1) <= 1u`
        matches!(ty, CardType::Attack | CardType::Skill)
    }

    fn on_enchant(&self, g: &mut Game, card: CardUid) {
        g.card_mut(card).add_keyword(Keywords::INNATE);
        g.card_mut(card).add_keyword(Keywords::RETAIN);
    }
}
