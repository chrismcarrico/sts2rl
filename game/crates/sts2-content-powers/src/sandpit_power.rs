// PORT-STATUS: done
//! `SandpitPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SandpitPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStartLate, AfterPowerAmountChanged, AfterCreatureAddedToCombat, AfterOstyRevived, BeforeSideTurnEnd
// Other overrides: Type, StackType, InstanceType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SandpitPower : PowerModel
// {
//     private const float _paddingDistanceFromMonster = 450f;
//     private const float _paddingDistanceFromOriginal = 50f;
//     private const float _tweenTime = 0.25f;
//     private int _initialAmount;
//     private float _initialTargetPosition;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     private IReadOnlyList<Creature> AllAffectedCreatures
//     {
//         get
//         {
//             Creature creature = Target.Player.Creature;
//             IReadOnlyList<Creature> pets = Target.Pets;
//             int num = 0;
//             Creature[] array = new Creature[1 + pets.Count];
//             array[num] = creature;
//             num++;
//             foreach (Creature item in pets)
//             {
//                 array[num] = item;
//                 num++;
//             }
//             return new _003C_003Ez__ReadOnlyArray<Creature>(array);
//         }
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (TestMode.IsOn)
//         {
//             return Task.CompletedTask;
//         }
//         NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Target);
//         _initialAmount = Amount;
//         _initialTargetPosition = creatureNode.GlobalPosition.X;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnStartLate(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal _, Creature? __, CardModel? cardSource)
//     {
//         if (!TestMode.IsOn && power == this)
//         {
//             await UpdateCreaturePositions();
//             if (LocalContext.IsMe(Target))
//             {
//                 int num = Mathf.Clamp(6 - Amount, 0, 5);
//                 NRunMusicController.Instance?.UpdateMusicParameter(TheInsatiable.TheInsatiableTrackName, num);
//             }
//         }
//     }
//     public override async Task AfterRemoved(Creature oldOwner)
//     {
//         if (oldOwner.IsDead || Target.IsDead)
//         {
//             return;
//         }
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Owner);
//             Tween tween = NCombatRoom.Instance.CreateTween();
//             float num = creatureNode.GlobalPosition.X - 450f;
//             foreach (Creature allAffectedCreature in AllAffectedCreatures)
//             {
//                 NCreature creatureNode2 = NCombatRoom.Instance.GetCreatureNode(allAffectedCreature);
//                 tween.Parallel().TweenProperty(creatureNode2, "global_position:x", num, 0.699999988079071).SetEase(Tween.EaseType.InOut)
//                     .SetTrans(Tween.TransitionType.Sine);
//             }
//         }
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_finisher");
//         await CreatureCmd.TriggerAnim(Owner, "EatPlayerTrigger", 0f);
//         await Cmd.Wait(0.5f);
//         foreach (Creature allAffectedCreature2 in AllAffectedCreatures)
//         {
//             if (TestMode.IsOff)
//             {
//                 NCreature creatureNode3 = NCombatRoom.Instance.GetCreatureNode(allAffectedCreature2);
//                 creatureNode3.Visuals.Visible = false;
//             }
//             if (allAffectedCreature2.IsPlayer || allAffectedCreature2.Monster is Osty)
//             {
//                 await CreatureCmd.Kill(allAffectedCreature2, force: true);
//             }
//         }
//     }
//     public override async Task AfterCreatureAddedToCombat(Creature creature)
//     {
//         if (creature.Side != Owner.Side)
//         {
//             await UpdateCreaturePositions();
//         }
//     }
//     public override async Task AfterOstyRevived(Creature osty)
//     {
//         await UpdateCreaturePositions();
//     }
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await UpdateCreaturePositions();
//         }
//     }
//     private async Task UpdateCreaturePositions()
//     {
//         if (TestMode.IsOn)
//         {
//             return;
//         }
//         NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Owner);
//         NCreature creatureNode2 = NCombatRoom.Instance.GetCreatureNode(Target);
//         float num = creatureNode.GlobalPosition.X - 450f;
//         float num2 = _initialTargetPosition + 50f;
//         float num3 = (num2 - num) / (float)_initialAmount;
//         int num4 = Mathf.Min(Amount, _initialAmount);
//         int num5 = Mathf.Max(Amount - _initialAmount, 0);
//         NCreature nCreature = creatureNode2;
//         float num6 = 0f;
//         Player player = Target?.Player;
//         if (player != null && player.IsOstyAlive && LocalContext.IsMe(Target))
//         {
//             NCreature creatureNode3 = NCombatRoom.Instance.GetCreatureNode(Target.Player.Osty);
//             nCreature = creatureNode3;
//             float x = NCreature.GetOstyOffsetFromPlayer(creatureNode3.Entity).X;
//             num2 += x;
//             num3 = (num2 - num) / (float)_initialAmount;
//             float num7 = 100f * (1f - (float)num4 / (float)_initialAmount);
//             num6 = x - num7;
//         }
//         float num8 = creatureNode.GlobalPosition.X - 400f + num3 * (float)num4 + num3 * ((float)num5 / ((float)num5 + 2f));
//         Tween tween = null;
//         foreach (Creature allAffectedCreature in AllAffectedCreatures)
//         {
//             float num9 = num8 - nCreature.GlobalPosition.X;
//             if (allAffectedCreature != nCreature.Entity)
//             {
//                 num9 = num8 - num6 - creatureNode2.GlobalPosition.X;
//             }
//             if (Math.Abs(num9) <= 5f || allAffectedCreature.IsDead)
//             {
//                 continue;
//             }
//             NCreature creatureNode4 = NCombatRoom.Instance.GetCreatureNode(allAffectedCreature);
//             if (creatureNode4 != null)
//             {
//                 if (tween == null)
//                 {
//                     tween = NCombatRoom.Instance.CreateTween().SetParallel().SetEase(Tween.EaseType.Out)
//                         .SetTrans(Tween.TransitionType.Cubic);
//                 }
//                 tween.TweenProperty(creatureNode4, "global_position:x", creatureNode4.GlobalPosition.X + num9, 0.25);
//             }
//         }
//         if (tween != null)
//         {
//             await tween.AwaitFinished(NCombatRoom.Instance);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SandpitPower;

// `Target` (set by the applying monster) is `PowerInst::target`.
// TestMode: this class is listed in `port/testmode_decisions.md` (test branch): `AfterApplied`,
// `AfterPowerAmountChanged`, `AfterCreatureAddedToCombat`, `AfterOstyRevived`, `BeforeSideTurnEnd` and
// `UpdateCreaturePositions` only move creature nodes / update music and are no-ops.
// DROPPED: `_initialAmount`, `_initialTargetPosition`: only read by `UpdateCreaturePositions`.
// DROPPED(AfterPowerAmountChanged): test branch is a no-op (node positions, music parameter).
// MP-OK: `LocalContext.IsMe(Target)` (music parameter, Osty node offset) is presentation only.
// MP-OK: `player.IsOstyAlive && LocalContext.IsMe(Target)` in `UpdateCreaturePositions`: node positions only.
// DROPPED(AfterCreatureAddedToCombat): test branch is a no-op (`UpdateCreaturePositions`).
// DROPPED(AfterOstyRevived): test branch is a no-op (`UpdateCreaturePositions`).
// DROPPED(BeforeSideTurnEnd): test branch is a no-op (`UpdateCreaturePositions`).

hooks! { impl Hooks<PowerRef> for SandpitPower {
    fn after_side_turn_start_late(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SandpitPower {
    fn after_removed(&self, cx: &mut Cx, me: PowerRef, old_owner: CreatureId) -> R {
        let target = cx.power(me).target.expect("SandpitPower.Target");
        if cx.is_dead(old_owner) || cx.is_dead(target) {
            return Ok(());
        }
        // MP: AllAffectedCreatures: `Target.Player.Creature`, then `Target.Pets` (the target player's own).
        let tp = cx.controller_of(target).expect("SandpitPower.Target is a player");
        let mut all: Vec<CreatureId> = vec![tp.creature()];
        all.extend(cx.pc(tp).pets.iter().copied());
        for c in all {
            if cx.creature(c).is_player || cx.creature(c).monster_id() == Some(MonsterId::Osty) {
                CreatureCmd::kill(cx, c, true)?;
            }
        }
        Ok(())
    }
}
