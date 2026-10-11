// PORT-STATUS: done
//! `BygoneEffigy` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/BygoneEffigy.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class BygoneEffigy : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 132, 127);
//     public override int MaxInitialHp => MinInitialHp;
//     private int SlashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 13);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SlowPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SLEEP_MOVE", InitialSleepMove, new SleepIntent());
//         MoveState moveState2 = new MoveState("WAKE_MOVE", WakeMove, new BuffIntent());
//         MoveState moveState3 = new MoveState("SLEEP_MOVE_2", SleepMove, new SleepIntent());
//         MoveState moveState4 = new MoveState("SLASHES_MOVE", SlashMove, new SingleAttackIntent(SlashDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState4;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState4;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task InitialSleepMove(IReadOnlyList<Creature> targets)
//     {
//         LocString line = MonsterModel.L10NMonsterLookup("BYGONE_EFFIGY.moves.SLEEP.speakLine1");
//         ThinkCmd.Play(line, Creature);
//         await Cmd.Wait(0.5f);
//     }
//     private Task SleepMove(IReadOnlyList<Creature> targets)
//     {
//         return Task.CompletedTask;
//     }
//     private async Task WakeMove(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff)
//         {
//             NRunMusicController.Instance?.TriggerEliteSecondPhase();
//         }
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 10m, Creature, null);
//         LocString line = MonsterModel.L10NMonsterLookup("BYGONE_EFFIGY.moves.SLEEP.speakLine2");
//         TalkCmd.Play(line, Creature, VfxColor.DarkGray, VfxDuration.Long);
//         await Cmd.Wait(0.5f);
//     }
//     private async Task SlashMove(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff)
//         {
//             Vector2? vector = null;
//             foreach (Creature target in targets)
//             {
//                 NCreature creatureNode = target.GetCreatureNode();
//                 if (creatureNode != null && (!vector.HasValue || vector.Value.X > creatureNode.GlobalPosition.X))
//                 {
//                     vector = creatureNode.GlobalPosition;
//                 }
//             }
//             NCreature creatureNode2 = Creature.GetCreatureNode();
//             Node2D node2D = creatureNode2?.GetSpecialNode<Node2D>("Visuals/SpineBoneNode");
//             if (creatureNode2 != null && node2D != null && vector.HasValue)
//             {
//                 node2D.Position = Vector2.Left * (vector.Value.X - creatureNode2.GlobalPosition.X - 300f);
//             }
//         }
//         NCombatRoom.Instance?.RadialBlur(VfxPosition.Left);
//         await DamageCmd.Attack(SlashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.1f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await Cmd.Wait(0.25f);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         animState.AddBranch("Hit", animState4);
//         animState2.AddBranch("Hit", animState4);
//         animState4.AddBranch("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct BygoneEffigy;

const SLASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 13);

impl Hooks<CreatureId> for BygoneEffigy {}

impl MonsterBehavior for BygoneEffigy {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let sleep = b.mv("SLEEP_MOVE", initial_sleep_move, vec![Intent::Sleep]);
            let wake = b.mv("WAKE_MOVE", wake_move, vec![Intent::Buff]);
            let sleep2 = b.mv("SLEEP_MOVE_2", sleep_move, vec![Intent::Sleep]);
            let slashes = b.mv("SLASHES_MOVE", slash_move, vec![Intent::SingleAttack(SLASH_DAMAGE.into())]);
            b.follow(sleep, wake);
            b.follow(wake, slashes);
            b.follow(sleep2, slashes);
            b.follow(slashes, slashes);
            b.initial(sleep);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::SlowPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
}

/// `InitialSleepMove`: only a thought bubble.
fn initial_sleep_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}

fn sleep_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}

fn wake_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(10), Some(me), None)?;
    Ok(())
}

fn slash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SLASH_DAMAGE))
}
