// PORT-STATUS: stub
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

pub struct Momentum;

impl Hooks<CardUid> for Momentum {}

impl EnchantmentBehavior for Momentum {
    fn ported(&self) -> bool {
        false
    }
}
