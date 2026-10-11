// PORT-STATUS: stub
//! `PossessStrengthPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PossessStrengthPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged, AfterDeath
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PossessStrengthPower : PowerModel
// {
//     private class Data
//     {
//         public Dictionary<Creature, decimal> stolenStrength = new Dictionary<Creature, decimal>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     private Dictionary<Creature, decimal> StolenStrength => GetInternalData<Data>().stolenStrength;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (applier != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!power.Owner.IsPlayer)
//         {
//             return Task.CompletedTask;
//         }
//         if (!(power is StrengthPower))
//         {
//             return Task.CompletedTask;
//         }
//         if (amount >= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         if (!StolenStrength.ContainsKey(power.Owner))
//         {
//             StolenStrength.Add(power.Owner, 0m);
//         }
//         StolenStrength[power.Owner] += amount;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented || creature != Owner)
//         {
//             return;
//         }
//         foreach (KeyValuePair<Creature, decimal> item in StolenStrength)
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, item.Key, -item.Value, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PossessStrengthPower;

impl Hooks<PowerRef> for PossessStrengthPower {}

impl PowerBehavior for PossessStrengthPower {
    fn ported(&self) -> bool {
        false
    }
}
