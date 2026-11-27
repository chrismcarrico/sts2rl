// PORT-STATUS: done
//! `SlipperyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SlipperyPower.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterDamageReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SlipperyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return amount;
//         }
//         if (amount < 1m)
//         {
//             return amount;
//         }
//         return 1m;
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage >= 1)
//         {
//             Flash();
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return amount * (decimal)combatState.Players.Count;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlipperyPower;

hooks! { impl Hooks<PowerRef> for SlipperyPower {
    fn modify_hp_lost_after_osty(&self, _g: &Game, me: PowerRef, target: CreatureId, amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != me.owner {
            return amount;
        }
        if amount < Dec::ONE {
            return amount;
        }
        Dec::ONE
    }

    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage >= 1 {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` and `GetScaledAmountForMultiplayer` overrides (listed in
// "Other overrides") are ported here.
// MP: the `Players.Count` of `GetScaledAmountForMultiplayer` is `g.players.len()`.
impl PowerBehavior for SlipperyPower {
    // MP: `ShouldScaleInMultiplayer => true`.
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
    // MP: `amount * Players.Count`.
    fn scaled_amount_for_multiplayer(&self, g: &Game, _applier: Option<CreatureId>, amount: Dec, _target: CreatureId, _card_source: Option<CardUid>) -> Dec {
        let players = Dec::from_i32(g.players.len() as i32);
        amount * players
    }
}
