// PORT-STATUS: done
//! `Sharp` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Sharp.cs`
//
// Other overrides: ShowAmount, CanEnchantCardType, EnchantDamageAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Sharp : EnchantmentModel
// {
//     public override bool ShowAmount => true;
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Attack;
//     }
//     public override decimal EnchantDamageAdditive(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Sharp;

impl Hooks<CardUid> for Sharp {}

impl EnchantmentBehavior for Sharp {
    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        ty == CardType::Attack
    }

    fn enchant_damage_additive(&self, g: &Game, card: CardUid, _original: Dec, props: ValueProp) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(enchantment(g, card).amount)
    }
}
