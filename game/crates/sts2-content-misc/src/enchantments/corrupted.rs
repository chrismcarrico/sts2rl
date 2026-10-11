// PORT-STATUS: stub
//! `Corrupted` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Corrupted.cs`
//
// Other overrides: HasExtraCardText, CanEnchantCardType, EnchantDamageMultiplicative, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Corrupted : EnchantmentModel
// {
//     private const decimal _damageAmount = 2m;
//     public override bool HasExtraCardText => true;
//     public override bool CanEnchantCardType(CardType cardType)
//     {
//         return cardType == CardType.Attack;
//     }
//     public override decimal EnchantDamageMultiplicative(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 1.5m;
//     }
//     public override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay? cardPlay)
//     {
//         await CreatureCmd.Damage(choiceContext, Card.Owner.Creature, 2m, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, Card);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Corrupted;

impl Hooks<CardUid> for Corrupted {}

impl EnchantmentBehavior for Corrupted {
    fn ported(&self) -> bool {
        false
    }
}
