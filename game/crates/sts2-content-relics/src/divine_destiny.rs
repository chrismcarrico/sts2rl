// PORT-STATUS: stub
//! `DivineDestiny` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DivineDestiny.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DivineDestiny : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(6));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DivineDestiny;

impl Hooks<RelicRef> for DivineDestiny {}

impl RelicBehavior for DivineDestiny {
    fn ported(&self) -> bool {
        false
    }
}
