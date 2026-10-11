// PORT-STATUS: stub
//! `PhialHolster` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PhialHolster.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PhialHolster : RelicModel
// {
//     private const string _potionSlotsKey = "PotionSlots";
//     private const string _potionCountKey = "Potions";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("PotionSlots", 1m),
//         new DynamicVar("Potions", 2m)
//     });
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.GainMaxPotionCount(DynamicVars["PotionSlots"].IntValue, Owner);
//         List<PotionModel> list = PotionFactory.CreateRandomPotionsOutOfCombat(Owner, DynamicVars["Potions"].IntValue, Owner.RunState.Rng.CombatPotionGeneration);
//         foreach (PotionModel item in list)
//         {
//             await PotionCmd.TryToProcure(item.ToMutable(), Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhialHolster;

impl Hooks<RelicRef> for PhialHolster {}

impl RelicBehavior for PhialHolster {
    fn ported(&self) -> bool {
        false
    }
}
