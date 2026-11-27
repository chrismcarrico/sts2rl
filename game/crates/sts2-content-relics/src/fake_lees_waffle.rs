// PORT-STATUS: done
//! `FakeLeesWaffle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeLeesWaffle.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, MerchantCost, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeLeesWaffle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool HasUponPickupEffect => true;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(10m));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.Heal(Owner.Creature, (decimal)Owner.Creature.MaxHp * (DynamicVars.Heal.BaseValue / 100m));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeLeesWaffle;

impl Hooks<RelicRef> for FakeLeesWaffle {}

impl RelicBehavior for FakeLeesWaffle {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let owner = cx.owner_creature(_me);
        let amount = Dec::from_i32(cx.creature(owner).max_hp) * (cx.relic_var(RelicId::FakeLeesWaffle, Var::Heal) / dec!(100));
        CreatureCmd::heal(cx, owner, amount)
    }
}
