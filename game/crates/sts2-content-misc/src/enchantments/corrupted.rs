// PORT-STATUS: done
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

/// `_damageAmount`
const DAMAGE_AMOUNT: Dec = dec!(2);

impl Hooks<CardUid> for Corrupted {}

impl EnchantmentBehavior for Corrupted {
    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        ty == CardType::Attack
    }

    fn enchant_damage_multiplicative(&self, _g: &Game, _card: CardUid, _original: Dec, props: ValueProp) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        dec!(1.5)
    }

    fn on_play(&self, cx: &mut Cx, card: CardUid, _play: &CardPlay) -> R {
        // `CreatureCmd.Damage(ctx, target, amount, props, Card)`: the dealer is the card's owner.
        let owner = cx.owner_creature(card);
        CreatureCmd::damage_one(cx, owner, DAMAGE_AMOUNT, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE, Some(owner), Some(card))?;
        Ok(())
    }
}
