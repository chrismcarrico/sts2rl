// PORT-STATUS: done
//! `PotionBelt` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PotionBelt.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PotionBelt : RelicModel
// {
//     private const string _potionSlotsKey = "PotionSlots";
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("PotionSlots", 2m));
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.GainMaxPotionCount(DynamicVars["PotionSlots"].IntValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PotionBelt;

impl Hooks<RelicRef> for PotionBelt {}

impl RelicBehavior for PotionBelt {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::PotionBelt, Var::PotionSlots).trunc_i32();
        PlayerCmd::gain_max_potion_count(cx.g, cx.owner(_me), n);
        Ok(())
    }
}
