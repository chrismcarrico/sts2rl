// PORT-STATUS: stub
//! `ConstrictPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ConstrictPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd, AfterDeath
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ConstrictPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await CreatureCmd.Damage(choiceContext, Owner, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ConstrictPower;

impl Hooks<PowerRef> for ConstrictPower {}

impl PowerBehavior for ConstrictPower {
    fn ported(&self) -> bool {
        false
    }
}
