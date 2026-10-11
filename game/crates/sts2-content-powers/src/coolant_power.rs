// PORT-STATUS: stub
//! `CoolantPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CoolantPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CoolantPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             int num = (from orb in Owner.Player.PlayerCombatState.OrbQueue.Orbs
//                 group orb by orb.Id).Count();
//             await CreatureCmd.GainBlock(Owner, num * Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CoolantPower;

impl Hooks<PowerRef> for CoolantPower {}

impl PowerBehavior for CoolantPower {
    fn ported(&self) -> bool {
        false
    }
}
