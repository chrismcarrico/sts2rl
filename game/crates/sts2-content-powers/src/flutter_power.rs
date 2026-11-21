// PORT-STATUS: done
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

use sts2_core::shared::hive::THIEVING_HOPPER_IS_HOVERING;

hooks! { impl Hooks<PowerRef> for FlutterPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        g.power_var(PowerId::FlutterPower, Var::DamageDecrease) / dec!(100)
    }

    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage != 0 && props.is_powered_attack() {
            PowerCmd::decrement(cx, me)?;
            if cx.power(me).amount <= 0 {
                // `StateLog.Last().GetNextState(Owner, Owner.Monster.RunRng.MonsterAi)`: the logged states
                // are moves, whose next state is their fixed follow-up (no RNG draw).
                let last = *cx.monster(me.owner).log.last().expect("state log is empty");
                let next_state = monster::next_state_id(cx.g, me.owner, last);
                // `StunnedMove` does nothing: the default stun.
                CreatureCmd::stun(cx, me.owner, Some(next_state))?;
                // `((ThievingHopper)Owner.Monster).IsHovering = false`
                assert!(cx.creature(me.owner).monster_id() == Some(MonsterId::ThievingHopper), "InvalidCastException: ThievingHopper");
                cx.monster_mut(me.owner).state[THIEVING_HOPPER_IS_HOVERING] = 0;
            }
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` override (listed in "Other overrides") is ported here.
impl PowerBehavior for FlutterPower {
    // MP: `ShouldScaleInMultiplayer => true` (the amount an enemy receives is scaled by the base
    // `GetScaledAmountForMultiplayer`).
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
}
