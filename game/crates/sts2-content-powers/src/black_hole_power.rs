// PORT-STATUS: done
//! `BlackHolePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BlackHolePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterStarsGained
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BlackHolePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Resources.StarsSpent > 0 && cardPlay.Card.Owner == Owner.Player && cardPlay.IsLastInSeries)
//         {
//             await DealDamageToAllEnemies();
//         }
//     }
//     public override async Task AfterStarsGained(int amount, Player gainer)
//     {
//         if (amount > 0 && gainer == Owner.Player)
//         {
//             await DealDamageToAllEnemies();
//         }
//     }
//     private async Task DealDamageToAllEnemies()
//     {
//         Flash();
//         await CreatureCmd.Damage(new BlockingPlayerChoiceContext(), CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `gainer == Owner.Player` through `player_of(me.owner)`.

pub struct BlackHolePower;

/// `DealDamageToAllEnemies()`
fn deal_damage_to_all_enemies(cx: &mut Cx, me: PowerRef) -> R {
    let enemies = cx.hittable_enemies();
    let amount = Dec::from_i32(cx.power(me).amount);
    CreatureCmd::damage(cx, &enemies, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
    Ok(())
}

hooks! { impl Hooks<PowerRef> for BlackHolePower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Resources.StarsSpent > 0 && cardPlay.Card.Owner == Owner.Player && cardPlay.IsLastInSeries`
        if play.resources.stars_spent > 0 && Some(cx.card(play.card).owner) == cx.player_of(me.owner) && play.is_last_in_series() {
            deal_damage_to_all_enemies(cx, me)?;
        }
        Ok(())
    }
    fn after_stars_gained(&self, cx: &mut Cx, me: PowerRef, gainer: PlayerId, amount: i32) -> R {
        // `amount > 0 && gainer == Owner.Player`
        if amount > 0 && cx.player_of(me.owner) == Some(gainer) {
            deal_damage_to_all_enemies(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for BlackHolePower {}
