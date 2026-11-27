// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for RollingBoulderPower {
    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(player) {
            return Ok(());
        }
        // `TestMode.IsOn` branch (`port/testmode_decisions.md`): one batched `DoDamage` over the
        // hittable enemies; the live branch deals the same damage as the boulder animation hits each one.
        let enemies = cx.hittable_enemies();
        let amount = cx.power(me).amount;
        // DoDamage: CreatureCmd.Damage(ctx, targets, Amount, ValueProp.Unpowered, Owner)
        CreatureCmd::damage(cx, &enemies, Dec::from_i32(amount), ValueProp::UNPOWERED, Some(me.owner), None)?;
        // SetAmount(Amount + DynamicVars.Damage.IntValue)
        let new_amount = cx.power(me).amount + cx.power_var(PowerId::RollingBoulderPower, Var::Damage).trunc_i32();
        PowerCmd::set_amount(cx, me, new_amount);
        Ok(())
    }
}}

impl PowerBehavior for RollingBoulderPower {}
