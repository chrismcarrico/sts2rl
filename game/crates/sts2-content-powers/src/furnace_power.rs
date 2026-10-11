// PORT-STATUS: stub
//! `FurnacePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FurnacePower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FurnacePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await ForgeCmd.Forge(Amount, Owner.Player, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FurnacePower;

impl Hooks<PowerRef> for FurnacePower {}

impl PowerBehavior for FurnacePower {
    fn ported(&self) -> bool {
        false
    }
}
