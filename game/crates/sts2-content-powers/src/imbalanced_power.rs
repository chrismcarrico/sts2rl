// PORT-STATUS: done
//! `ImbalancedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ImbalancedPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ImbalancedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && result.WasFullyBlocked)
//         {
//             Flash();
//             if (!(Owner.Monster is BowlbugRock bowlbugRock))
//             {
//                 await CreatureCmd.Stun(Owner);
//             }
//             else
//             {
//                 bowlbugRock.IsOffBalance = true;
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ImbalancedPower;

use crate::helpers_monsters_hive::BOWLBUG_ROCK_IS_OFF_BALANCE;

hooks! { impl Hooks<PowerRef> for ImbalancedPower {
    fn after_damage_given(&self, cx: &mut Cx, me: PowerRef, dealer: Option<CreatureId>, result: &DamageResult, _props: ValueProp, _target: CreatureId, _card_source: Option<CardUid>) -> R {
        if dealer == Some(me.owner) && result.was_fully_blocked {
            if cx.creature(me.owner).monster_id() != Some(MonsterId::BowlbugRock) {
                CreatureCmd::stun(cx, me.owner, None)?;
            } else {
                // `bowlbugRock.IsOffBalance = true`
                cx.monster_mut(me.owner).state[BOWLBUG_ROCK_IS_OFF_BALANCE] = 1;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for ImbalancedPower {}
