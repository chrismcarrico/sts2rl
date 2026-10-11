// PORT-STATUS: stub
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

impl Hooks<PowerRef> for ReattachPower {}

impl PowerBehavior for ReattachPower {
    fn ported(&self) -> bool {
        false
    }
}
