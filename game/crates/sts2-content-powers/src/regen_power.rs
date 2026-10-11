// PORT-STATUS: stub
//! `RegenPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RegenPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RegenPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner) && !Owner.IsDead)
//         {
//             Flash();
//             await CreatureCmd.Heal(Owner, Amount);
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RegenPower;

impl Hooks<PowerRef> for RegenPower {}

impl PowerBehavior for RegenPower {
    fn ported(&self) -> bool {
        false
    }
}
