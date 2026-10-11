// PORT-STATUS: done
//! `WeakPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/WeakPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class WeakPower : PowerModel
// {
//     private const string _damageDecrease = "DamageDecrease";
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("DamageDecrease", 0.75m));
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (dealer != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         decimal num = DynamicVars["DamageDecrease"].BaseValue;
//         PaperKrane paperKrane = target?.Player?.GetRelic<PaperKrane>();
//         if (paperKrane != null)
//         {
//             num = paperKrane.ModifyWeakMultiplier(target, num, props, dealer, cardSource);
//         }
//         DebilitatePower power = dealer.GetPower<DebilitatePower>();
//         if (power != null)
//         {
//             num = power.ModifyWeakMultiplier(dealer, num, props, dealer, cardSource);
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

pub struct WeakPower;

hooks! { impl Hooks<PowerRef> for WeakPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if dealer != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        let num = g.power_var(PowerId::WeakPower, Var::DamageDecrease);
        shared::multipliers::weak_multiplier(g, num, target, props, me.owner)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::tick_down_duration(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for WeakPower {}
