// PORT-STATUS: stub
//! `Mango` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Mango.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Mango : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(14m));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Mango;

impl Hooks<RelicRef> for Mango {}

impl RelicBehavior for Mango {
    fn ported(&self) -> bool {
        false
    }
}
