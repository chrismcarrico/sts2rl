// PORT-STATUS: done
//! `KnockdownPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/KnockdownPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType, InstanceType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class KnockdownPower : PowerModel
// {
//     private const string _applierTag = "Applier";
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Applier"));
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         ((StringVar)DynamicVars["Applier"]).StringValue = PlatformUtil.GetPlayerName(RunManager.Instance.NetService.Platform, Applier.Player.NetId);
//         return Task.CompletedTask;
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
//         if (dealer == Applier)
//         {
//             return 1m;
//         }
//         return Amount;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KnockdownPower;

// Only applied by the multiplayer-only `Knockdown`; ported literally.
// MP-OK: `AfterApplied` only sets the `Applier` StringVar (`GetPlayerName(.., Applier.Player.NetId)`), description only.
hooks! { impl Hooks<PowerRef> for KnockdownPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp,
                                    dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        if dealer == g.power(me).applier {
            return Dec::ONE;
        }
        Dec::from_i32(g.power(me).amount)
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for KnockdownPower {}
