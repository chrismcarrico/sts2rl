// PORT-STATUS: done
//! `Parafright` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Parafright.cs`
//
// Other overrides: AttackSfx, DeathSfx, MinInitialHp, MaxInitialHp, HasDeathSfx, ShouldDisappearFromDoom, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Parafright : MonsterModel
// {
//     public const string healSfx = "event:/sfx/enemy/enemy_attacks/obscura/obscura_hologram_heal";
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/obscura/obscura_hologram_attack";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/obscura/obscura_hologram_die";
//     public override int MinInitialHp => 21;
//     public override int MaxInitialHp => MinInitialHp;
//     private int SlamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 16);
//     public override bool HasDeathSfx => false;
//     public override bool ShouldDisappearFromDoom => false;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<IllusionPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SLAM_MOVE", SlamMove, new SingleAttackIntent(SlamDamage));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task SlamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SlamDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState nextState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState = new AnimState("attack");
//         AnimState state = new AnimState("die");
//         AnimState animState2 = new AnimState("hurt");
//         AnimState animState3 = new AnimState("hurt_stunned");
//         AnimState nextState2 = new AnimState("stunned_loop", isLooping: true);
//         AnimState animState4 = new AnimState("spawn");
//         AnimState animState5 = new AnimState("wake_up");
//         AnimState animState6 = new AnimState("stun");
//         animState4.NextState = nextState;
//         animState.NextState = nextState;
//         animState2.NextState = nextState;
//         animState5.NextState = nextState;
//         animState6.NextState = nextState2;
//         animState3.NextState = nextState2;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState4, controller);
//         creatureAnimator.AddAnyState("Attack", animState);
//         creatureAnimator.AddAnyState("Hit", animState2, () => !Creature.GetPower<IllusionPower>().IsReviving);
//         creatureAnimator.AddAnyState("Hit", animState3, () => Creature.GetPower<IllusionPower>().IsReviving);
//         creatureAnimator.AddAnyState("StunTrigger", animState6);
//         creatureAnimator.AddAnyState("WakeUpTrigger", animState5);
//         creatureAnimator.AddAnyState("Dead", state, () => !CombatState.GetTeammatesOf(Creature).Any((Creature t) => t != null && t.IsPrimaryEnemy && t.IsAlive));
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct Parafright;

const SLAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 16);

// MP-OK: `GetTeammatesOf(Creature)` in the animator's Dead condition: enemy side, animation only.
impl Hooks<CreatureId> for Parafright {}

impl MonsterBehavior for Parafright {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let slam = b.mv("SLAM_MOVE", slam_move, vec![Intent::SingleAttack(SLAM_DAMAGE.into())]);
            b.follow(slam, slam);
            b.initial(slam);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::IllusionPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}

fn slam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SLAM_DAMAGE), 1)
}
