// PORT-STATUS: stub
//! `BiasedCognitionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BiasedCognitionPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BiasedCognitionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FocusPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Apply<FocusPower>(new ThrowingPlayerChoiceContext(), Owner, -Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BiasedCognitionPower;

impl Hooks<PowerRef> for BiasedCognitionPower {}

impl PowerBehavior for BiasedCognitionPower {
    fn ported(&self) -> bool {
        false
    }
}
