// PORT-STATUS: stub
//! `RunicCapacitor` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RunicCapacitor.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RunicCapacitor : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(3));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await OrbCmd.AddSlots(Owner, DynamicVars.Repeat.IntValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RunicCapacitor;

impl Hooks<RelicRef> for RunicCapacitor {}

impl RelicBehavior for RunicCapacitor {
    fn ported(&self) -> bool {
        false
    }
}
