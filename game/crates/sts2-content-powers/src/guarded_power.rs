// PORT-STATUS: done
//! `GuardedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GuardedPower.cs`
//
// Hooks overridden in C#: AfterDeath, ModifyDamageMultiplicative
// Other overrides: Type, StackType, InstanceType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GuardedPower : PowerModel
// {
//     private const string _applierTag = "Applier";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Applier"));
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         ((StringVar)DynamicVars["Applier"]).StringValue = PlatformUtil.GetPlayerName(RunManager.Instance.NetService.Platform, Applier.Player.NetId);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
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
//         return 0.5m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GuardedPower;

hooks! { impl Hooks<PowerRef> for GuardedPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && Some(creature) == cx.power(me).applier {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

    fn modify_damage_multiplicative(&self, _g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        dec!(0.5)
    }
}}

// MP-OK: `AfterApplied` only fills the `Applier` StringVar (`GetPlayerName(.., Applier.Player.NetId)`): presentation.
impl PowerBehavior for GuardedPower {}
