// PORT-STATUS: done
//! `IntangiblePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/IntangiblePower.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterModifyingHpLostAfterOsty, ModifyDamageCap, AfterModifyingDamageAmount, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class IntangiblePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return amount;
//         }
//         if (target != Owner)
//         {
//             return amount;
//         }
//         if (amount < 1m)
//         {
//             return amount;
//         }
//         return 1m;
//     }
//     public override Task AfterModifyingHpLostAfterOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageCap(Creature? target, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return decimal.MaxValue;
//         }
//         return 1m;
//     }
//     public override Task AfterModifyingDamageAmount(CardModel? cardSource)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IntangiblePower;

hooks! { impl Hooks<PowerRef> for IntangiblePower {
    fn modify_hp_lost_after_osty(&self, g: &Game, me: PowerRef, target: CreatureId, amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if !hook::in_progress(g) {
            return amount;
        }
        if target != me.owner {
            return amount;
        }
        if amount < Dec::ONE {
            return amount;
        }
        Dec::ONE
    }

    fn modify_damage_cap(&self, _g: &Game, me: PowerRef, target: Option<CreatureId>, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Option<Dec> {
        if target != Some(me.owner) {
            return None;
        }
        Some(Dec::ONE)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }

    // DROPPED(AfterModifyingHpLostAfterOsty): only `Flash()`.
    // DROPPED(AfterModifyingDamageAmount): only `Flash()`.
}}

impl PowerBehavior for IntangiblePower {}
