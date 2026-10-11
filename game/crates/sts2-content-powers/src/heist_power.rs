// PORT-STATUS: stub
//! `HeistPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HeistPower.cs`
//
// Hooks overridden in C#: BeforeDeath
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HeistPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override Task BeforeDeath(Creature target)
//     {
//         if (Owner != target)
//         {
//             return Task.CompletedTask;
//         }
//         if (CombatState.RunState.CurrentRoom is CombatRoom combatRoom)
//         {
//             combatRoom.AddExtraReward(Target.Player, new GoldReward(Amount, Target.Player, wasGoldStolenBack: true));
//         }
//         CombatState.RunState.CurrentMapPointHistoryEntry?.GetEntry(Target.Player.NetId).MarkLootReturned(Amount);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HeistPower;

impl Hooks<PowerRef> for HeistPower {}

impl PowerBehavior for HeistPower {
    fn ported(&self) -> bool {
        false
    }
}
