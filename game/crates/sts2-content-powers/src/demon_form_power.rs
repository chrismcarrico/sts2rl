// PORT-STATUS: stub
//! `DemonFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DemonFormPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DemonFormPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DemonFormPower;

impl Hooks<PowerRef> for DemonFormPower {}

impl PowerBehavior for DemonFormPower {
    fn ported(&self) -> bool {
        false
    }
}
