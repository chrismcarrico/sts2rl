// PORT-STATUS: done
//! `ReflectPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReflectPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReflectPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.BlockedDamage > 0 && props.IsPoweredAttack() && dealer != null)
//         {
//             await CreatureCmd.Damage(choiceContext, dealer, result.BlockedDamage, ValueProp.Unpowered, Owner, null);
//         }
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReflectPower;

hooks! { impl Hooks<PowerRef> for ReflectPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.blocked_damage > 0 && props.is_powered_attack() {
            if let Some(dealer) = dealer {
                CreatureCmd::damage_one(cx, dealer, Dec::from_i32(result.blocked_damage), ValueProp::UNPOWERED, Some(me.owner), None)?;
            }
        }
        Ok(())
    }
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ReflectPower {}
