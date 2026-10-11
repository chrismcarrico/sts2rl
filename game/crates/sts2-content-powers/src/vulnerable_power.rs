// PORT-STATUS: done
//! `VulnerablePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VulnerablePower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VulnerablePower : PowerModel
// {
//     private const string _damageIncrease = "DamageIncrease";
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("DamageIncrease", 1.5m));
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
//         decimal num = DynamicVars["DamageIncrease"].BaseValue;
//         if (dealer != null)
//         {
//             PaperPhrog paperPhrog = dealer.Player?.GetRelic<PaperPhrog>();
//             if (paperPhrog != null)
//             {
//                 num = paperPhrog.ModifyVulnerableMultiplier(target, num, props, dealer, cardSource);
//             }
//             CrueltyPower power = dealer.GetPower<CrueltyPower>();
//             if (power != null)
//             {
//                 num = power.ModifyVulnerableMultiplier(target, num, props, dealer, cardSource);
//             }
//         }
//         DebilitatePower power2 = target.GetPower<DebilitatePower>();
//         if (power2 != null)
//         {
//             num = power2.ModifyVulnerableMultiplier(target, num, props, dealer, cardSource);
//         }
//         return num;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.TickDownDuration(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VulnerablePower;

hooks! { impl Hooks<PowerRef> for VulnerablePower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        let num = g.power_var(PowerId::VulnerablePower, Var::DamageIncrease);
        shared::multipliers::vulnerable_multiplier(g, num, me.owner, props, dealer)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::tick_down_duration(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for VulnerablePower {}
