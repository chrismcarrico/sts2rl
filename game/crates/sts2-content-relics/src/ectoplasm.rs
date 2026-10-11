// PORT-STATUS: stub
//! `Ectoplasm` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Ectoplasm.cs`
//
// Hooks overridden in C#: ModifyGoldGained, AfterModifyingGoldGained, ModifyMaxEnergy
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Ectoplasm : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyGoldGained(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return 0m;
//     }
//     public override Task AfterModifyingGoldGained(Player player, decimal amount)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Ectoplasm;

impl Hooks<RelicRef> for Ectoplasm {}

impl RelicBehavior for Ectoplasm {
    fn ported(&self) -> bool {
        false
    }
}
