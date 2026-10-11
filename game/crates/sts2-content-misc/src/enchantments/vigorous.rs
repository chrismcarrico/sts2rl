// PORT-STATUS: done
//! `Vigorous` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Vigorous.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: ShowAmount, CanEnchantCardType, EnchantDamageAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Vigorous : EnchantmentModel
// {
//     public override bool ShowAmount => true;
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Attack;
//     }
//     public override decimal EnchantDamageAdditive(decimal originalDamage, ValueProp props)
//     {
//         if (Status != EnchantmentStatus.Normal)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return Amount;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card != Card)
//         {
//             return Task.CompletedTask;
//         }
//         Status = EnchantmentStatus.Disabled;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Vigorous;

hooks! { impl Hooks<CardUid> for Vigorous {
    fn after_card_played(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        if play.card != me {
            return Ok(());
        }
        // `Status = EnchantmentStatus.Disabled`
        enchantment_mut(cx.g, me).disabled = true;
        Ok(())
    }
}}

impl EnchantmentBehavior for Vigorous {
    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        ty == CardType::Attack
    }

    fn enchant_damage_additive(&self, g: &Game, card: CardUid, _original: Dec, props: ValueProp) -> Dec {
        // `Status != EnchantmentStatus.Normal`
        if enchantment(g, card).disabled {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(enchantment(g, card).amount)
    }
}
