// PORT-STATUS: stub
//! `DelicateFrond` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DelicateFrond.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DelicateFrond : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task BeforeCombatStart()
//     {
//         Flash();
//         while (Owner.HasOpenPotionSlots)
//         {
//             PotionModel potion = PotionFactory.CreateRandomPotionOutOfCombat(Owner, Owner.RunState.Rng.CombatPotionGeneration).ToMutable();
//             if (!(await PotionCmd.TryToProcure(potion, Owner)).success)
//             {
//                 break;
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DelicateFrond;

impl Hooks<RelicRef> for DelicateFrond {}

impl RelicBehavior for DelicateFrond {
    fn ported(&self) -> bool {
        false
    }
}
