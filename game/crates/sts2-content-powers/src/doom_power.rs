// PORT-STATUS: done
//! `DoomPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DoomPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: Type, StackType, AmountLabelColor
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DoomPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Color AmountLabelColor => PowerModel._normalAmountLabelColor;
//     public static async Task DoomKill(IReadOnlyList<Creature> creatures)
//     {
//         if (creatures.Count == 0)
//         {
//             return;
//         }
//         ICombatState combatState = creatures.First().CombatState;
//         foreach (Creature creature in creatures)
//         {
//             await PlayVfx(creature);
//             await CreatureCmd.Kill(creature);
//         }
//         await Hook.AfterDiedToDoom(combatState, creatures);
//     }
//     public static IReadOnlyList<Creature> GetDoomedCreatures(IReadOnlyList<Creature> creatures)
//     {
//         return creatures.Where((Creature c) => c.GetPower<DoomPower>()?.IsOwnerDoomed() ?? false).ToList();
//     }
//     public bool IsOwnerDoomed()
//     {
//         return Owner.CurrentHp <= Amount;
//     }
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!CombatManager.Instance.IsOverOrEnding && participants.Contains(Owner) && !Owner.IsDead && IsOwnerDoomed())
//         {
//             IReadOnlyList<Creature> doomedCreatures = GetDoomedCreatures(Owner.CombatState.GetCreaturesOnSide(side));
//             if (doomedCreatures.First() == Owner)
//             {
//                 await DoomKill(doomedCreatures);
//             }
//         }
//     }
//     private static async Task PlayVfx(Creature creature)
//     {
//         NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(creature);
//         if (nCreature == null)
//         {
//             return;
//         }
//         bool flag = false;
//         if (creature.IsMonster)
//         {
//             flag = Hook.ShouldDie(creature.Player?.RunState ?? creature.CombatState.RunState, creature.CombatState, creature, out AbstractModel _) && creature.Monster.ShouldDisappearFromDoom;
//         }
//         StartDoomAnim(nCreature, flag);
//         NDoomOverlayVfx orCreate = NDoomOverlayVfx.GetOrCreate();
//         if (orCreate != null && !orCreate.IsInsideTree())
//         {
//             NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(orCreate);
//         }
//         List<Creature> source = (from c in creature.CombatState.GetTeammatesOf(creature)
//             where c.IsAlive
//             select c).ToList();
//         if (flag)
//         {
//             if (source.Count() != 1 || source.First() != creature)
//             {
//                 await Cmd.Wait(0.25f);
//             }
//             else
//             {
//                 await Cmd.Wait(1.5f);
//             }
//         }
//     }
//     private static void StartDoomAnim(NCreature creature, bool shouldDie)
//     {
//         Task task = null;
//         if (shouldDie)
//         {
//             creature.Entity.Monster?.OnDieToDoom();
//             Tween tween = creature.AnimDisableUi();
//             tween.TweenCallback(Callable.From(creature.QueueFreeSafely));
//             task = WaitForTween(tween, creature);
//             if (creature.SpineAnimation.IsValid)
//             {
//                 creature.SetAnimationTrigger("Hit");
//                 MegaTrackEntry currentTrack = creature.SpineAnimation.GetCurrentTrack();
//                 if (currentTrack?.GetAnimationName() == "hurt")
//                 {
//                     currentTrack.SetTrackTime(0.1f);
//                     currentTrack.SetTimeScale(0f);
//                 }
//             }
//             NCombatRoom.Instance?.RemoveCreatureNode(creature);
//         }
//         NDoomVfx nDoomVfx = NDoomVfx.Create(creature.Visuals, creature.Hitbox.GlobalPosition, creature.Hitbox.Size, shouldDie);
//         NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nDoomVfx);
//         if (shouldDie)
//         {
//             _003C_003Ey__InlineArray2<Task> buffer = default;
//             buffer[0] = task;
//             buffer[1] = nDoomVfx.VfxTask;
//             creature.DeathAnimationTask = Task.WhenAll(buffer);
//         }
//     }
//     private static async Task WaitForTween(Tween t, Node owner)
//     {
//         await t.AwaitFinished(owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DoomPower;

/// `DoomPower.DoomKill(creatures)`. `PlayVfx` (and with it `Monster.OnDieToDoom`, which only hides nodes) is presentation.
pub fn doom_kill(cx: &mut Cx, creatures: &[CreatureId]) -> R {
    if creatures.is_empty() {
        return Ok(());
    }
    for &creature in creatures {
        CreatureCmd::kill(cx, creature, false)?;
    }
    hook::after_died_to_doom(cx, creatures)
}

/// `DoomPower.GetDoomedCreatures(creatures)`
pub fn get_doomed_creatures(g: &Game, creatures: &[CreatureId]) -> Vec<CreatureId> {
    creatures.iter().copied().filter(|&c| g.get_power(c, PowerId::DoomPower).is_some_and(|p| is_owner_doomed(g, p))).collect()
}

/// `IsOwnerDoomed()`
pub fn is_owner_doomed(g: &Game, me: PowerRef) -> bool {
    g.creature(me.owner).hp <= g.power(me).amount
}

hooks! { impl Hooks<PowerRef> for DoomPower {
    fn before_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, participants: &[CreatureId]) -> R {
        if !hook::is_over_or_ending(cx.g) && participants.contains(&me.owner) && !cx.is_dead(me.owner) && is_owner_doomed(cx.g, me) {
            let on_side: Vec<CreatureId> = cx.creatures_on_side(side).to_vec();
            let doomed_creatures = get_doomed_creatures(cx.g, &on_side);
            // Only the first doomed creature's power performs the kill, for all of them at once.
            if doomed_creatures.first() == Some(&me.owner) {
                doom_kill(cx, &doomed_creatures)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for DoomPower {}
