// PORT-STATUS: blocked
//! `IllusionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/IllusionPower.cs`
//
// Hooks overridden in C#: ShouldPowerBeRemovedOnDeath, AfterDeath, ShouldAllowHitting, ShouldCreatureBeRemovedFromCombatAfterDeath, AfterCombatEnd
// Other overrides: Type, StackType, ShouldPlayVfx, InitInternalData, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class IllusionPower : PowerModel
// {
//     private class Data
//     {
//         public bool isReviving;
//     }
//     public const string stunTrigger = "StunTrigger";
//     public const string wakeUpTrigger = "WakeUpTrigger";
//     private string? _followUpStateId;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldPlayVfx => false;
//     public string? FollowUpStateId
//     {
//         get
//         {
//             return _followUpStateId;
//         }
//         set
//         {
//             AssertMutable();
//             _followUpStateId = value;
//         }
//     }
//     public bool IsReviving => GetInternalData<Data>().isReviving;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override bool ShouldPowerBeRemovedOnDeath(PowerModel power)
//     {
//         if (power.Type == PowerType.Debuff)
//         {
//             return !(power is ITemporaryPower);
//         }
//         return false;
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (Owner.HasPower<MinionPower>())
//         {
//             return Task.CompletedTask;
//         }
//         return PowerCmd.Apply<MinionPower>(new ThrowingPlayerChoiceContext(), Owner, 1m, null, null);
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Owner)
//         {
//             await CreatureCmd.TriggerAnim(Owner, "StunTrigger", 0f);
//             GetInternalData<Data>().isReviving = true;
//             MoveState state = new MoveState("REVIVE_MOVE", ReviveMove, new HealIntent())
//             {
//                 FollowUpStateId = (FollowUpStateId ?? Owner.Monster.MoveStateMachine.StateLog.Last().Id),
//                 MustPerformOnceBeforeTransitioning = true
//             };
//             Owner.Monster.SetMoveImmediate(state);
//         }
//     }
//     public override bool ShouldAllowHitting(Creature creature)
//     {
//         if (creature != Owner)
//         {
//             return true;
//         }
//         if (IsReviving)
//         {
//             return false;
//         }
//         return true;
//     }
//     public override bool ShouldCreatureBeRemovedFromCombatAfterDeath(Creature creature)
//     {
//         if (creature != Owner)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterCombatEnd(CombatRoom room)
//     {
//         if (!Owner.IsAlive)
//         {
//             await CreatureCmd.TriggerAnim(Owner, "Dead", 0.1f);
//         }
//     }
//     private async Task ReviveMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Owner, "WakeUpTrigger", 0f);
//         GetInternalData<Data>().isReviving = false;
//         await CreatureCmd.Heal(Owner, Owner.MaxHp - Owner.CurrentHp);
//         if (Owner.Monster is Parafright)
//         {
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/obscura/obscura_hologram_heal");
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IllusionPower;

/// `Data.isReviving` (public getter `IsReviving`).
pub const IS_REVIVING: usize = 0;
/// `FollowUpStateId` (public setter): the follow-up state's index in the owner's move graph **plus one**; 0 is null.
pub const FOLLOW_UP_STATE: usize = 1;

/// Name of the registered move that stands in for the dynamically built `REVIVE_MOVE` state.
pub const REVIVE_MOVE: &str = "IllusionPower.ReviveMove";

/// `ReviveMove(targets)`
pub fn revive_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    if let Some(p) = cx.get_power(me, PowerId::IllusionPower) {
        cx.power_mut(p).data[IS_REVIVING] = 0;
    }
    let (max, hp) = (cx.creature(me).max_hp, cx.creature(me).hp);
    CreatureCmd::heal(cx, me, Dec::from_i32(max - hp))?;
    Ok(())
}

hooks! { impl Hooks<PowerRef> for IllusionPower {
    fn should_power_be_removed_on_death(&self, g: &Game, _me: PowerRef, power: PowerRef) -> bool {
        let id = g.power(power).id;
        if power_b(id).power_type(g, power) == PowerType::Debuff {
            // !(power is ITemporaryPower)
            return id.def().base == PowerBase::None;
        }
        false
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && creature == me.owner {
            cx.power_mut(me).data[IS_REVIVING] = 1;
            // BLOCKED(core): dynamic-move-state. C# builds `new MoveState("REVIVE_MOVE", ReviveMove, new HealIntent())
            // { FollowUpStateId = FollowUpStateId ?? StateLog.Last().Id, MustPerformOnceBeforeTransitioning = true }`
            // and calls `Owner.Monster.SetMoveImmediate(state)`. The engine's graphs are static, so this reuses the
            // injected stun state (same follow-up / must-perform-once rules): the intent reads as Stun instead of
            // Heal and `monster::is_stunned` is true while reviving. `monster::stun_internal_with` cannot be used
            // because it refuses dead creatures (`Creature.StunInternal` does, `SetMoveImmediate` does not).
            let graph = monster::graph_of(cx.g, me.owner);
            let follow = match cx.power(me).data[FOLLOW_UP_STATE] {
                0 => *cx.monster(me.owner).log.last().expect("state log is empty"),
                s => (s - 1) as u8,
            };
            // `NextMove.CanTransitionAway`
            let can = match cx.monster(me.owner).next_move {
                None => true,
                Some(nm) => {
                    let must = nm == monster::STUNNED || matches!(graph.states[nm as usize].kind, monster::StateKind::Move { must_perform_once: true, .. });
                    !must || cx.monster(me.owner).performed_at_least_once
                }
            };
            if can {
                let m = cx.monster_mut(me.owner);
                m.stunned_follow_up = Some(follow);
                m.stun_move = Some(sts2_core::dotnet::hash::deterministic_hash_code(REVIVE_MOVE));
                m.next_move = Some(monster::STUNNED);
                m.performed_at_least_once = false;
                m.current = Some(monster::STUNNED);
            }
        }
        Ok(())
    }

    fn should_allow_hitting(&self, g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if creature != me.owner {
            return true;
        }
        if g.power(me).data[IS_REVIVING] != 0 {
            return false;
        }
        true
    }

    fn should_creature_be_removed_from_combat_after_death(&self, _g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if creature != me.owner {
            return true;
        }
        false
    }

    // DROPPED(AfterCombatEnd): only triggers the "Dead" animation.
}}

impl PowerBehavior for IllusionPower {
    fn ported(&self) -> bool {
        false
    }

    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if cx.has_power(me.owner, PowerId::MinionPower) {
            return Ok(());
        }
        PowerCmd::apply(cx, PowerId::MinionPower, me.owner, Dec::ONE, None, None)?;
        Ok(())
    }
}
