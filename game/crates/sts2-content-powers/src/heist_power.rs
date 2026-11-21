// PORT-STATUS: done
//! `HeistPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HeistPower.cs`
//
// Hooks overridden in C#: BeforeDeath
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HeistPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override Task BeforeDeath(Creature target)
//     {
//         if (Owner != target)
//         {
//             return Task.CompletedTask;
//         }
//         if (CombatState.RunState.CurrentRoom is CombatRoom combatRoom)
//         {
//             combatRoom.AddExtraReward(Target.Player, new GoldReward(Amount, Target.Player, wasGoldStolenBack: true));
//         }
//         CombatState.RunState.CurrentMapPointHistoryEntry?.GetEntry(Target.Player.NetId).MarkLootReturned(Amount);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HeistPower;

hooks! { impl Hooks<PowerRef> for HeistPower {
    fn before_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId) -> R {
        if me.owner != creature {
            return Ok(());
        }
        // `CombatState.RunState.CurrentRoom is CombatRoom combatRoom`: a sandbox combat has no room to
        // carry rewards.
        // MP: `AddExtraReward(Target.Player, new GoldReward(Amount, Target.Player, wasGoldStolenBack: true))`:
        // the robbed player gets the gold back.
        if cx.in_run() {
            let amount = cx.power(me).amount;
            let robbed = cx.power(me).target.and_then(|t| cx.player_of(t)).expect("Target.Player");
            run::add_extra_reward_for(cx.g, robbed, Reward::Gold { min: amount, max: amount, amount: Some(amount), stolen_back: true, rng: None });
        }
        // MP-OK: `MarkLootReturned` on `Target.Player.NetId`'s history entry: run-history bookkeeping only.
        Ok(())
    }
}}

impl PowerBehavior for HeistPower {}
