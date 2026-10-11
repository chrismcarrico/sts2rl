// PORT-STATUS: stub
//! `NutritiousOyster` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NutritiousOyster.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NutritiousOyster : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(11m));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NutritiousOyster;

impl Hooks<RelicRef> for NutritiousOyster {}

impl RelicBehavior for NutritiousOyster {
    fn ported(&self) -> bool {
        false
    }
}
