// PORT-STATUS: stub
//! `TerritorialPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TerritorialPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TerritorialPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TerritorialPower;

impl Hooks<PowerRef> for TerritorialPower {}

impl PowerBehavior for TerritorialPower {
    fn ported(&self) -> bool {
        false
    }
}
