// PORT-STATUS: done
//! `DoubleDamagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DoubleDamagePower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DoubleDamagePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (dealer != Owner && !Owner.Pets.Contains(dealer))
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DoubleDamagePower;

hooks! { impl Hooks<PowerRef> for DoubleDamagePower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !crate::helpers_silent::is_owner_or_pet(g, me.owner, dealer) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        if card_source.is_none() {
            return Dec::ONE;
        }
        Dec::from_i32(2)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for DoubleDamagePower {}
