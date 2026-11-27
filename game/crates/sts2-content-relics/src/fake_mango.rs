// PORT-STATUS: done
//! `FakeMango` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeMango.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, MerchantCost, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeMango : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool HasUponPickupEffect => true;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(3m));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeMango;

impl Hooks<RelicRef> for FakeMango {}

impl RelicBehavior for FakeMango {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let max_hp = cx.relic_var(RelicId::FakeMango, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), max_hp)
    }
}
