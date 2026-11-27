// PORT-STATUS: done
//! `RoyaltiesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/RoyaltiesPower.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class RoyaltiesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         room.AddExtraReward(Owner.Player, new GoldReward(Amount, Owner.Player));
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoyaltiesPower;

hooks! { impl Hooks<PowerRef> for RoyaltiesPower {
    fn after_combat_end(&self, cx: &mut Cx, me: PowerRef, _room: &RoomInfo) -> R {
        // MP: `room.AddExtraReward(Owner.Player, new GoldReward(Amount, Owner.Player))`.
        // A sandbox combat has no room (and no rewards), so there is nothing to add to.
        if cx.in_run() {
            let amount = cx.power(me).amount;
            let player = cx.player_of(me.owner).expect("Owner.Player");
            run::add_extra_reward_for(cx.g, player, Reward::gold(amount));
        }
        Ok(())
    }
}}

impl PowerBehavior for RoyaltiesPower {}
