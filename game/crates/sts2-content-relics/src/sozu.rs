// PORT-STATUS: stub
//! `Sozu` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Sozu.cs`
//
// Hooks overridden in C#: ShouldProcurePotion, ModifyMaxEnergy
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Sozu : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override bool ShouldProcurePotion(PotionModel potion, Player player)
//     {
//         return player != Owner;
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

pub struct Sozu;

impl Hooks<RelicRef> for Sozu {}

impl RelicBehavior for Sozu {
    fn ported(&self) -> bool {
        false
    }
}
