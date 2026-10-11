// PORT-STATUS: done
//! `SlowPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SlowPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, ModifyDamageMultiplicative, AfterModifyingDamageAmount, AfterSideTurnStart
// Other overrides: Type, StackType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SlowPower : PowerModel
// {
//     private const string _slowAmountKey = "SlowAmount";
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => DynamicVars["SlowAmount"].IntValue * 10;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("SlowAmount", 0m));
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         DynamicVars["SlowAmount"].BaseValue++;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 1m + 0.1m * DynamicVars["SlowAmount"].BaseValue;
//     }
//     public override Task AfterModifyingDamageAmount(CardModel? cardSource)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         DynamicVars["SlowAmount"].BaseValue = 0m;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlowPower;

/// `DynamicVars["SlowAmount"]` of this instance (the canonical base is 0, so the slot holds the value itself).
const SLOW_AMOUNT: usize = 0;

/// `DynamicVars["SlowAmount"].BaseValue`
fn slow_amount(g: &Game, me: PowerRef) -> Dec {
    g.power_var(PowerId::SlowPower, Var::SlowAmount) + Dec::from_i32(g.power(me).data[SLOW_AMOUNT])
}

hooks! { impl Hooks<PowerRef> for SlowPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, _play: &CardPlay) -> R {
        cx.power_mut(me).data[SLOW_AMOUNT] += 1;
        Ok(())
    }

    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        Dec::ONE + dec!(0.1) * slow_amount(g, me)
    }

    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        // DynamicVars["SlowAmount"].BaseValue = 0m
        cx.power_mut(me).data[SLOW_AMOUNT] = 0;
        Ok(())
    }

    // DROPPED(AfterModifyingDamageAmount): only `Flash()`.
}}

impl PowerBehavior for SlowPower {
    /// `DisplayAmount => DynamicVars["SlowAmount"].IntValue * 10`
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        slow_amount(g, me).trunc_i32() * 10
    }
}
