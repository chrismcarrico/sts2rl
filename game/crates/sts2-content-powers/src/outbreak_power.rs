// PORT-STATUS: done
//! `OutbreakPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/OutbreakPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType, DisplayAmount, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class OutbreakPower : PowerModel
// {
//     private class Data
//     {
//         public int timesPoisoned;
//     }
//     public const int poisonThreshold = 3;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => GetInternalData<Data>().timesPoisoned;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (applier == Owner && !(amount <= 0m) && power is PoisonPower)
//         {
//             Data data = GetInternalData<Data>();
//             data.timesPoisoned++;
//             if (data.timesPoisoned >= 3)
//             {
//                 InvokeDisplayAmountChanged();
//                 Flash();
//                 await CreatureCmd.Damage(choiceContext, Owner.CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//                 data.timesPoisoned %= 3;
//             }
//             InvokeDisplayAmountChanged();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `Data.timesPoisoned`
pub const TIMES_POISONED: usize = 0;

pub struct OutbreakPower;

hooks! { impl Hooks<PowerRef> for OutbreakPower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if applier == Some(me.owner) && !(amount <= Dec::ZERO) && cx.power(power).id == PowerId::PoisonPower {
            cx.power_mut(me).data[TIMES_POISONED] += 1;
            // The C# compares against the literal 3 (`poisonThreshold`), not the `Repeat` var.
            if cx.power(me).data[TIMES_POISONED] >= 3 {
                let enemies = cx.hittable_enemies();
                let damage = Dec::from_i32(cx.power(me).amount);
                CreatureCmd::damage(cx, &enemies, damage, ValueProp::UNPOWERED, Some(me.owner), None)?;
                cx.power_mut(me).data[TIMES_POISONED] %= 3;
            }
        }
        Ok(())
    }

}}

impl PowerBehavior for OutbreakPower {
    /// `DisplayAmount => timesPoisoned`
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        g.power(me).data[TIMES_POISONED]
    }

}
