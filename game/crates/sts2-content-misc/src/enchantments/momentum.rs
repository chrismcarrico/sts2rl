// PORT-STATUS: done
//! `Momentum` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Momentum.cs`
//
// Other overrides: HasExtraCardText, ShowAmount, CanEnchantCardType, OnPlay, EnchantDamageAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Momentum : EnchantmentModel
// {
//     private int _extraDamage;
//     public override bool HasExtraCardText => true;
//     public override bool ShowAmount => true;
//     private int ExtraDamage
//     {
//         get
//         {
//             return _extraDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamage = value;
//         }
//     }
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Attack;
//     }
//     public override Task OnPlay(PlayerChoiceContext choiceContext, CardPlay? cardPlay)
//     {
//         ExtraDamage += Amount;
//         return Task.CompletedTask;
//     }
//     public override decimal EnchantDamageAdditive(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return ExtraDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Momentum;

/// `_extraDamage`
const EXTRA_DAMAGE: usize = 0;

impl Hooks<CardUid> for Momentum {}

impl EnchantmentBehavior for Momentum {
    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        ty == CardType::Attack
    }

    fn on_play(&self, cx: &mut Cx, card: CardUid, _play: &CardPlay) -> R {
        let e = enchantment_mut(cx.g, card);
        e.state[EXTRA_DAMAGE] += e.amount;
        Ok(())
    }

    fn enchant_damage_additive(&self, g: &Game, card: CardUid, _original: Dec, props: ValueProp) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        Dec::from_i32(enchantment(g, card).state[EXTRA_DAMAGE])
    }
}
