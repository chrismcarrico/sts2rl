// PORT-STATUS: stub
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

pub struct Vigorous;

impl Hooks<CardUid> for Vigorous {}

impl EnchantmentBehavior for Vigorous {
    fn ported(&self) -> bool {
        false
    }
}
