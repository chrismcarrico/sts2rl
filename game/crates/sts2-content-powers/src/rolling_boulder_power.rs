// PORT-STATUS: stub
//! `RollingBoulderPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RollingBoulderPower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RollingBoulderPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(5m, ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         Flash();
//         if (TestMode.IsOn)
//         {
//             await DoDamage(choiceContext, CombatState.HittableEnemies);
//         }
//         else
//         {
//             List<Task> damageTasks = new List<Task>();
//             NRollingBoulderVfx nRollingBoulderVfx = NRollingBoulderVfx.Create(CombatState.HittableEnemies, Amount);
//             nRollingBoulderVfx.Connect(NRollingBoulderVfx.SignalName.HitCreature, Callable.From((NCreature c) =>
//             {
//                 damageTasks.Add(DoDamage(choiceContext, new _003C_003Ez__ReadOnlySingleElementList<Creature>(c.Entity)));
//             }));
//             SignalAwaiter signalAwaiter = nRollingBoulderVfx.ToSignal(nRollingBoulderVfx, NRollingBoulderVfx.SignalName.Finished);
//             NCombatRoom.Instance?.CombatVfxContainer.CallDeferred(Node.MethodName.AddChild, nRollingBoulderVfx);
//             await signalAwaiter;
//             await Task.WhenAll(damageTasks);
//         }
//         SetAmount(Amount + DynamicVars.Damage.IntValue);
//     }
//     private Task<IEnumerable<DamageResult>> DoDamage(PlayerChoiceContext choiceContext, IEnumerable<Creature> targets)
//     {
//         return CreatureCmd.Damage(choiceContext, targets, Amount, ValueProp.Unpowered, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RollingBoulderPower;

impl Hooks<PowerRef> for RollingBoulderPower {}

impl PowerBehavior for RollingBoulderPower {
    fn ported(&self) -> bool {
        false
    }
}
