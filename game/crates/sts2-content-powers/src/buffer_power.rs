// PORT-STATUS: done
//! `BufferPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BufferPower.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOstyLate, AfterModifyingHpLostAfterOsty
// Other overrides: Type, StackType, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BufferPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override decimal ModifyHpLostAfterOstyLate(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return amount;
//         }
//         return 0m;
//     }
//     public override async Task AfterModifyingHpLostAfterOsty()
//     {
//         await PowerCmd.Decrement(this);
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return (decimal)((combatState.Players.Count - 1) * 2 + 1) * amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BufferPower;

hooks! { impl Hooks<PowerRef> for BufferPower {
    fn modify_hp_lost_after_osty_late(&self, _g: &Game, me: PowerRef, target: CreatureId, amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != me.owner {
            return amount;
        }
        Dec::ZERO
    }

    fn after_modifying_hp_lost_after_osty(&self, cx: &mut Cx, me: PowerRef) -> R {
        PowerCmd::decrement(cx, me)
    }
}}

// DROPPED: GetScaledAmountForMultiplayer: one player, the amount is unchanged.
impl PowerBehavior for BufferPower {}
