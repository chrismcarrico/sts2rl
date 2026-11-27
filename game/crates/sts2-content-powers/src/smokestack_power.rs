// PORT-STATUS: done
//! `SmokestackPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SmokestackPower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SmokestackPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (card.Type == CardType.Status && creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `creator.Creature == Owner` through the hook's creator.

pub struct SmokestackPower;

hooks! { impl Hooks<PowerRef> for SmokestackPower {
    fn after_card_generated_for_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid, creator: Option<PlayerId>) -> R {
        // creator != null && creator.Creature == Owner
        if cx.card(card).ty() == CardType::Status && creator.is_some_and(|p| p.creature() == me.owner) {
            let targets = cx.hittable_enemies();
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage(cx, &targets, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SmokestackPower {}
