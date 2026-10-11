// PORT-STATUS: stub
//! `ChosenCheese` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ChosenCheese.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ChosenCheese : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(1m));
//     public override async Task AfterCombatEnd(CombatRoom _)
//     {
//         Flash();
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChosenCheese;

impl Hooks<RelicRef> for ChosenCheese {}

impl RelicBehavior for ChosenCheese {
    fn ported(&self) -> bool {
        false
    }
}
