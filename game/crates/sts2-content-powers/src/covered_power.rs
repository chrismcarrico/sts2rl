// PORT-STATUS: done
//! `CoveredPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CoveredPower.cs`
//
// Hooks overridden in C#: AfterDeath, ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType, InstanceType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CoveredPower : PowerModel
// {
//     private const string _applierTag = "Applier";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Applier"));
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         ((StringVar)DynamicVars["Applier"]).StringValue = PlatformUtil.GetPlayerName(RunManager.Instance.NetService.Platform, Applier.Player.NetId);
//         InterceptPower interceptPower = Applier.GetPower<InterceptPower>();
//         if (interceptPower == null)
//         {
//             interceptPower = await PowerCmd.Apply<InterceptPower>(new ThrowingPlayerChoiceContext(), Applier, 1m, Owner, null);
//         }
//         interceptPower.AddCoveredCreature(Owner);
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
//         return 0m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CoveredPower;

// Only applied by the multiplayer-only `Intercept`; ported literally.
hooks! { impl Hooks<PowerRef> for CoveredPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && Some(creature) == cx.power(me).applier {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
    fn modify_damage_multiplicative(&self, _g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp,
                                    _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        Dec::ZERO
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for CoveredPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // MP-OK: the `Applier` StringVar (`GetPlayerName(.., Applier.Player.NetId)`) is the description only.
        let applier = cx.power(me).applier.expect("Applier");
        let mut intercept_power = cx.get_power(applier, PowerId::InterceptPower);
        if intercept_power.is_none() {
            intercept_power = PowerCmd::apply(cx, PowerId::InterceptPower, applier, Dec::ONE, Some(me.owner), None)?;
        }
        // interceptPower.AddCoveredCreature(Owner): `InterceptPower` keeps `Data.coveredCreatures`
        // as a bit set over creature handles in its `data` (see `intercept_power.rs`).
        if let Some(ip) = intercept_power {
            let c = me.owner.0 as usize;
            assert!(c < 128, "creature handle out of range for the covered set");
            cx.power_mut(ip).data[c / 32] |= (1u32 << (c % 32)) as i32;
        }
        Ok(())
    }
}
