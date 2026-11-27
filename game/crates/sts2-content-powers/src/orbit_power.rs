// PORT-STATUS: done
//! `OrbitPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/OrbitPower.cs`
//
// Hooks overridden in C#: AfterEnergySpent
// Other overrides: Type, StackType, DisplayAmount, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class OrbitPower : PowerModel
// {
//     private class Data
//     {
//         public int energySpent;
//         public int triggerCount;
//     }
//     private const int _energyIncrement = 4;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => 4 - GetInternalData<Data>().energySpent % 4;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(4));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterEnergySpent(CardModel card, int amount)
//     {
//         if (card.Owner.Creature == Owner && amount > 0)
//         {
//             Data data = GetInternalData<Data>();
//             data.energySpent += amount;
//             int triggers = data.energySpent / 4 - data.triggerCount;
//             if (triggers > 0)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(Amount * triggers, Owner.Player);
//                 data.triggerCount += triggers;
//             }
//             InvokeDisplayAmountChanged();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `Data.energySpent`
const ENERGY_SPENT: usize = 0;
/// `Data.triggerCount`
const TRIGGER_COUNT: usize = 1;
/// `_energyIncrement`
const ENERGY_INCREMENT: i32 = 4;

pub struct OrbitPower;

hooks! { impl Hooks<PowerRef> for OrbitPower {
    fn after_energy_spent(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, amount: i32) -> R {
        // MP: `if (card.Owner.Creature == Owner && amount > 0)`
        if cx.owner_creature(_card) == me.owner && amount > 0 {
            cx.power_mut(me).data[ENERGY_SPENT] += amount;
            let data = cx.power(me).data;
            let triggers = data[ENERGY_SPENT] / ENERGY_INCREMENT - data[TRIGGER_COUNT];
            if triggers > 0 {
                let gain = Dec::from_i32(cx.power(me).amount * triggers);
                PlayerCmd::gain_energy(cx, cx.owner(_card), gain)?;
                cx.power_mut(me).data[TRIGGER_COUNT] += triggers;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for OrbitPower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        ENERGY_INCREMENT - g.power(me).data[ENERGY_SPENT] % ENERGY_INCREMENT
    }
}
