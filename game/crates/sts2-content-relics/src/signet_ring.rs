// PORT-STATUS: stub
//! `SignetRing` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SignetRing.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SignetRing : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(999));
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SignetRing;

impl Hooks<RelicRef> for SignetRing {}

impl RelicBehavior for SignetRing {
    fn ported(&self) -> bool {
        false
    }
}
