// PORT-STATUS: stub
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

pub struct OrbitPower;

impl Hooks<PowerRef> for OrbitPower {}

impl PowerBehavior for OrbitPower {
    fn ported(&self) -> bool {
        false
    }
}
