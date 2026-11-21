// PORT-STATUS: done
//! `GoldenPearl` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GoldenPearl.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GoldenPearl : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(150));
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GoldenPearl;

impl Hooks<RelicRef> for GoldenPearl {}

impl RelicBehavior for GoldenPearl {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        PlayerCmd::gain_gold(cx, cx.owner(_me), cx.relic_var(RelicId::GoldenPearl, Var::Gold))
    }
}
