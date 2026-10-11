// PORT-STATUS: stub
//! `LeesWaffle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LeesWaffle.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LeesWaffle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(7m));
//     public override async Task AfterObtained()
//     {
//         Creature creature = Owner.Creature;
//         await CreatureCmd.GainMaxHp(creature, DynamicVars.MaxHp.BaseValue);
//         await CreatureCmd.Heal(creature, creature.MaxHp - creature.CurrentHp);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LeesWaffle;

impl Hooks<RelicRef> for LeesWaffle {}

impl RelicBehavior for LeesWaffle {
    fn ported(&self) -> bool {
        false
    }
}
