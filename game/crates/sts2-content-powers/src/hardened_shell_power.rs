// PORT-STATUS: done
//! `HardenedShellPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HardenedShellPower.cs`
//
// Hooks overridden in C#: ModifyHpLostBeforeOstyLate, AfterModifyingHpLostBeforeOsty, AfterDamageReceived, BeforeSideTurnStart
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, DisplayAmount, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HardenedShellPower : PowerModel
// {
//     private class Data
//     {
//         public decimal damageReceivedThisTurn;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override int DisplayAmount => (int)Math.Max(0m, (decimal)Amount - GetInternalData<Data>().damageReceivedThisTurn);
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override decimal ModifyHpLostBeforeOstyLate(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return amount;
//         }
//         if (amount == 0m)
//         {
//             return amount;
//         }
//         return Math.Min(amount, (decimal)Amount - GetInternalData<Data>().damageReceivedThisTurn);
//     }
//     public override Task AfterModifyingHpLostBeforeOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (result.WasFullyBlocked)
//         {
//             return Task.CompletedTask;
//         }
//         Data internalData = GetInternalData<Data>();
//         internalData.damageReceivedThisTurn += (decimal)result.UnblockedDamage;
//         InvokeDisplayAmountChanged();
//         if (internalData.damageReceivedThisTurn >= (decimal)Amount)
//         {
//             Owner.HpDisplay = HpDisplay.InfiniteWithNumbers;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         GetInternalData<Data>().damageReceivedThisTurn = 0m;
//         InvokeDisplayAmountChanged();
//         Owner.HpDisplay = HpDisplay.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HardenedShellPower;

/// `Data.damageReceivedThisTurn` (a decimal in the C#, but only ever incremented by int `UnblockedDamage`).
const DAMAGE_RECEIVED_THIS_TURN: usize = 0;

// DROPPED(AfterModifyingHpLostBeforeOsty): Flash() only.
hooks! { impl Hooks<PowerRef> for HardenedShellPower {
    fn modify_hp_lost_before_osty_late(&self, g: &Game, me: PowerRef, target: CreatureId, amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != me.owner {
            return amount;
        }
        if amount == Dec::ZERO {
            return amount;
        }
        let p = g.power(me);
        amount.min(Dec::from_i32(p.amount - p.data[DAMAGE_RECEIVED_THIS_TURN]))
    }

    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target != me.owner {
            return Ok(());
        }
        if result.was_fully_blocked {
            return Ok(());
        }
        cx.power_mut(me).data[DAMAGE_RECEIVED_THIS_TURN] += result.unblocked_damage;
        if cx.power(me).data[DAMAGE_RECEIVED_THIS_TURN] >= cx.power(me).amount {
            cx.creature_mut(me.owner).hp_display = HpDisplay::InfiniteWithNumbers;
        }
        Ok(())
    }

    fn before_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, _participants: &[CreatureId]) -> R {
        cx.power_mut(me).data[DAMAGE_RECEIVED_THIS_TURN] = 0;
        cx.creature_mut(me.owner).hp_display = HpDisplay::Normal;
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` override (listed in "Other overrides") is ported here.
impl PowerBehavior for HardenedShellPower {
    // MP: `ShouldScaleInMultiplayer => true`.
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        let p = g.power(me);
        (p.amount - p.data[DAMAGE_RECEIVED_THIS_TURN]).max(0)
    }
}
