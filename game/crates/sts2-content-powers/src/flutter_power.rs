// PORT-STATUS: stub
//! `FlutterPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FlutterPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterDamageReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FlutterPower : PowerModel
// {
//     private const string _damageDecreaseKey = "DamageDecrease";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("DamageDecrease", 50m));
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return DynamicVars["DamageDecrease"].BaseValue / 100m;
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage != 0 && props.IsPoweredAttack())
//         {
//             await PowerCmd.Decrement(this);
//             if (Amount <= 0)
//             {
//                 await CreatureCmd.TriggerAnim(Owner, "StunTrigger", 0.6f);
//                 string nextState = Owner.Monster.MoveStateMachine.StateLog.Last().GetNextState(Owner, Owner.Monster.RunRng.MonsterAi);
//                 await CreatureCmd.Stun(Owner, StunnedMove, nextState);
//                 ((ThievingHopper)Owner.Monster).IsHovering = false;
//                 SfxCmd.StopLoop("event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_hover_loop");
//                 Flash();
//                 await Cmd.Wait(0.25f);
//             }
//         }
//     }
//     private Task StunnedMove(IReadOnlyList<Creature> targets)
//     {
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlutterPower;

impl Hooks<PowerRef> for FlutterPower {}

impl PowerBehavior for FlutterPower {
    fn ported(&self) -> bool {
        false
    }
}
