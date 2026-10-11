// PORT-STATUS: done
//! `ForbiddenGrimoirePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ForbiddenGrimoirePower.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ForbiddenGrimoirePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         for (int i = 0; i < Amount; i++)
//         {
//             room.AddExtraReward(Owner.Player, new CardRemovalReward(Owner.Player));
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ForbiddenGrimoirePower;

hooks! { impl Hooks<PowerRef> for ForbiddenGrimoirePower {
    fn after_combat_end(&self, cx: &mut Cx, me: PowerRef, _room: &RoomInfo) -> R {
        // `room.AddExtraReward(Owner.Player, new CardRemovalReward(Owner.Player))`. A sandbox combat has no room.
        if !cx.in_run() {
            return Ok(());
        }
        for _ in 0..cx.power(me).amount {
            crate::helpers_necrobinder::add_extra_reward(cx.g, sts2_core::run::types::Reward::CardRemoval);
        }
        Ok(())
    }
}}

impl PowerBehavior for ForbiddenGrimoirePower {}
