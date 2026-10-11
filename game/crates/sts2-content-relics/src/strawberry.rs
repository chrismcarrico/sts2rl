// PORT-STATUS: stub
//! `Strawberry` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Strawberry.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Strawberry : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(7m));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Strawberry;

impl Hooks<RelicRef> for Strawberry {}

impl RelicBehavior for Strawberry {
    fn ported(&self) -> bool {
        false
    }
}
