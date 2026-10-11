// PORT-STATUS: stub
//! `NemesisPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NemesisPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NemesisPower : PowerModel
// {
//     private bool _shouldApplyIntangible;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             _shouldApplyIntangible = !_shouldApplyIntangible;
//             if (_shouldApplyIntangible)
//             {
//                 Flash();
//                 await PowerCmd.Apply<IntangiblePower>(choiceContext, Owner, 1m, Owner, null);
//             }
//             else if (Owner.HasPower<IntangiblePower>())
//             {
//                 await PowerCmd.Remove(Owner.GetPower<IntangiblePower>());
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NemesisPower;

impl Hooks<PowerRef> for NemesisPower {}

impl PowerBehavior for NemesisPower {
    fn ported(&self) -> bool {
        false
    }
}
