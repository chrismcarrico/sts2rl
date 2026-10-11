// PORT-STATUS: stub
//! `RitualPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RitualPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RitualPower : PowerModel
// {
//     private bool _wasJustAppliedByEnemy;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new IHoverTip[1] { HoverTipFactory.FromPower<StrengthPower>() };
//     private bool WasJustAppliedByEnemy
//     {
//         get
//         {
//             return _wasJustAppliedByEnemy;
//         }
//         set
//         {
//             AssertMutable();
//             _wasJustAppliedByEnemy = value;
//         }
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (Owner.IsEnemy)
//         {
//             WasJustAppliedByEnemy = true;
//         }
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             if (WasJustAppliedByEnemy)
//             {
//                 WasJustAppliedByEnemy = false;
//                 return;
//             }
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RitualPower;

impl Hooks<PowerRef> for RitualPower {}

impl PowerBehavior for RitualPower {
    fn ported(&self) -> bool {
        false
    }
}
