// PORT-STATUS: done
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
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        PlayerCmd::gain_gold(cx, cx.owner(_me), cx.relic_var(RelicId::SignetRing, Var::Gold))
    }
}
