// PORT-STATUS: stub
//! `BattlewornDummyTimeLimitPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BattlewornDummyTimeLimitPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BattlewornDummyTimeLimitPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         if (Amount > 1)
//         {
//             await PowerCmd.Decrement(this);
//             return;
//         }
//         if (Owner.CombatState.Encounter is BattlewornDummyEventEncounter battlewornDummyEventEncounter)
//         {
//             battlewornDummyEventEncounter.RanOutOfTime = true;
//         }
//         await CreatureCmd.Escape(Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BattlewornDummyTimeLimitPower;

impl Hooks<PowerRef> for BattlewornDummyTimeLimitPower {}

impl PowerBehavior for BattlewornDummyTimeLimitPower {
    fn ported(&self) -> bool {
        false
    }
}
