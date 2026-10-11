// PORT-STATUS: done
//! `ReattachPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReattachPower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldAllowHitting, ShouldCreatureBeRemovedFromCombatAfterDeath
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, InitInternalData, ShouldPowerBeRemovedAfterOwnerDeath, ShouldOwnerDeathTriggerFatal
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReattachPower : PowerModel
// {
//     private class Data
//     {
//         public bool isReviving;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override bool ShouldScaleInMultiplayer => true;
//     private bool IsReviving => GetInternalData<Data>().isReviving;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public async Task DoReattach()
//     {
//         if (!AreAllOtherSegmentsDead())
//         {
//             (NCombatRoom.Instance?.GetCreatureNode(Owner))?.GetSpecialNode<NDecimillipedeSegmentVfx>("%NDecimillipedeSegmentVfx")?.Regenerate();
//             GetInternalData<Data>().isReviving = false;
//             NCombatRoom.Instance?.SetCreatureIsInteractable(Owner, on: true);
//             await CreatureCmd.Heal(Owner, Amount);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented || Owner != creature)
//         {
//             return;
//         }
//         if (!AreAllOtherSegmentsDead() || !Owner.IsDead)
//         {
//             GetInternalData<Data>().isReviving = true;
//             if (creature.Monster is DecimillipedeSegment decimillipedeSegment)
//             {
//                 Owner.Monster.SetMoveImmediate(decimillipedeSegment.DeadState);
//             }
//             NCombatRoom.Instance?.SetCreatureIsInteractable(Owner, on: false);
//         }
//         else
//         {
//             await Cmd.Wait(0.25f, ignoreCombatEnd: true);
//             DoFadeOutOnAllSegments();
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
//     public override bool ShouldPowerBeRemovedAfterOwnerDeath()
//     {
//         return false;
//     }
//     public override bool ShouldOwnerDeathTriggerFatal()
//     {
//         return AreAllOtherSegmentsDead();
//     }
//     private void DoFadeOutOnAllSegments()
//     {
//         List<NCreature> list = new List<NCreature>();
//         foreach (Creature enemy in CombatState.Enemies)
//         {
//             NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(enemy);
//             if (nCreature != null)
//             {
//                 nCreature.AnimHideIntent();
//                 list.Add(nCreature);
//             }
//         }
//         NMonsterDeathVfx nMonsterDeathVfx = NMonsterDeathVfx.Create(list);
//         if (nMonsterDeathVfx == null || list.Count <= 0)
//         {
//             return;
//         }
//         Node parent = list[0].GetParent();
//         parent.AddChildSafely(nMonsterDeathVfx);
//         parent.MoveChildSafely(nMonsterDeathVfx, list[0].GetIndex());
//         Task deathAnimationTask = TaskHelper.RunSafely(PlayVfxAndThenRemoveNodes(nMonsterDeathVfx, list));
//         foreach (NCreature item in list)
//         {
//             item.DeathAnimationTask = deathAnimationTask;
//             NCombatRoom.Instance?.RemoveCreatureNode(item);
//         }
//     }
//     private async Task PlayVfxAndThenRemoveNodes(NMonsterDeathVfx vfx, List<NCreature> creatures)
//     {
//         await Cmd.Wait(0.25f, ignoreCombatEnd: true);
//         await vfx.PlayVfx();
//         foreach (NCreature creature in creatures)
//         {
//             creature.QueueFreeSafely();
//         }
//     }
//     private IEnumerable<Creature> GetOtherSegments()
//     {
//         return from c in Owner.CombatState.GetTeammatesOf(Owner).Except(new _003C_003Ez__ReadOnlySingleElementList<Creature>(Owner))
//             where c.HasPower<ReattachPower>()
//             select c;
//     }
//     private bool AreAllOtherSegmentsDead()
//     {
//         return GetOtherSegments().All((Creature s) => s.IsDead);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReattachPower;

/// `Data.isReviving`
pub const IS_REVIVING: usize = 0;

/// `GetOtherSegments()` / `AreAllOtherSegmentsDead()`
fn are_all_other_segments_dead(g: &Game, me: PowerRef) -> bool {
    g.teammates_of(me.owner).into_iter().filter(|&c| c != me.owner && g.has_power(c, PowerId::ReattachPower)).all(|s| g.is_dead(s))
}

/// `ReattachPower.DoReattach()`: called by `DecimillipedeSegment.ReattachMove` (the node calls are presentation).
pub fn do_reattach(cx: &mut Cx, me: PowerRef) -> R {
    if !are_all_other_segments_dead(cx.g, me) {
        cx.power_mut(me).data[IS_REVIVING] = 0;
        let amount = Dec::from_i32(cx.power(me).amount);
        CreatureCmd::heal(cx, me.owner, amount)?;
    }
    Ok(())
}

hooks! { impl Hooks<PowerRef> for ReattachPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if was_removal_prevented || me.owner != creature {
            return Ok(());
        }
        if !are_all_other_segments_dead(cx.g, me) || !cx.is_dead(me.owner) {
            cx.power_mut(me).data[IS_REVIVING] = 1;
            // `creature.Monster is DecimillipedeSegment`: `SetMoveImmediate(segment.DeadState)`.
            if matches!(
                cx.creature(creature).monster_id(),
                Some(MonsterId::DecimillipedeSegmentFront | MonsterId::DecimillipedeSegmentMiddle | MonsterId::DecimillipedeSegmentBack)
            ) {
                // The lookup only fails while the segment monsters are still unported stubs (no DEAD_MOVE state).
                if let Some(dead) = monster::graph_of(cx.g, me.owner).index_of("DEAD_MOVE") {
                    monster::set_move_immediate(cx.g, me.owner, dead, false);
                }
            }
        }
        // else: only the fade-out VFX of all segments.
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
}}

impl PowerBehavior for ReattachPower {
    fn should_power_be_removed_after_owner_death(&self, _g: &Game, _me: PowerRef) -> bool {
        false
    }

    fn should_owner_death_trigger_fatal(&self, g: &Game, me: PowerRef) -> bool {
        are_all_other_segments_dead(g, me)
    }
}
