// PORT-STATUS: stub
//! `BlackBlood` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BlackBlood.cs`
//
// Hooks overridden in C#: AfterCombatVictory
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BlackBlood : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(12m));
//     public override async Task AfterCombatVictory(CombatRoom _)
//     {
//         if (!Owner.Creature.IsDead)
//         {
//             Flash();
//             await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlackBlood;

impl Hooks<RelicRef> for BlackBlood {}

impl RelicBehavior for BlackBlood {
    fn ported(&self) -> bool {
        false
    }
}
